// Lightweight real-time Vietnamese Telex & VNI composer for the simulated iPhone keyboard.
// Only transforms an ASCII word at the cursor end when the typed key is a valid tone or vowel mark;
// existing OS IME Unicode input passes through untouched.

const BASE_VOWELS: Record<string, string[]> = {
  a: ['a', 'á', 'à', 'ả', 'ã', 'ạ'],
  ă: ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ'],
  â: ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ'],
  e: ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'],
  ê: ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ'],
  i: ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị'],
  o: ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'],
  ô: ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ'],
  ơ: ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ'],
  u: ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'],
  ư: ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự'],
  y: ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'],
};

const CHAR_INFO = new Map<string, { base: string; tone: number; upper: boolean }>();
for (const [base, forms] of Object.entries(BASE_VOWELS)) {
  forms.forEach((ch, tone) => {
    CHAR_INFO.set(ch, { base, tone, upper: false });
    CHAR_INFO.set(ch.toUpperCase(), { base, tone, upper: true });
  });
}

function withTone(ch: string, tone: number): string {
  const info = CHAR_INFO.get(ch);
  if (!info) return ch;
  const next = BASE_VOWELS[info.base]?.[tone] ?? ch;
  return info.upper ? next.toUpperCase() : next;
}

function withBase(ch: string, newBase: string): string {
  const info = CHAR_INFO.get(ch);
  const nextBase = BASE_VOWELS[newBase]?.[info?.tone ?? 0] ?? newBase;
  return info?.upper ? nextBase.toUpperCase() : nextBase;
}

function findToneTargetIndex(chars: string[]): number {
  const vowelIndices: number[] = [];
  for (let i = 0; i < chars.length; i++) {
    const ch = chars[i];
    if (CHAR_INFO.has(ch)) {
      // Skip 'u' in 'qu...' or 'i' in 'gi...' when followed by another vowel
      const lower = ch.toLowerCase();
      const prevLower = i > 0 ? chars[i - 1].toLowerCase() : '';
      const nextIsVowel = i + 1 < chars.length && CHAR_INFO.has(chars[i + 1]);
      if (((prevLower === 'q' && lower === 'u') || (prevLower === 'g' && lower === 'i')) && nextIsVowel) {
        continue;
      }
      vowelIndices.push(i);
    }
  }
  if (vowelIndices.length === 0) return -1;
  if (vowelIndices.length === 1) return vowelIndices[0];

  // Prioritize marked vowels (ă â ê ô ơ ư)
  for (const idx of vowelIndices) {
    const base = CHAR_INFO.get(chars[idx])?.base;
    if (base && ['ă', 'â', 'ê', 'ô', 'ơ', 'ư'].includes(base)) return idx;
  }

  // Standard Vietnamese tone placement for 2 vs 3 vowels
  if (vowelIndices.length === 2) {
    const lastIdx = vowelIndices[1];
    const hasFinalConsonant = lastIdx < chars.length - 1;
    return hasFinalConsonant ? vowelIndices[1] : vowelIndices[0];
  }
  return vowelIndices[1];
}

function applyTone(word: string, tone: number): string | null {
  const chars = Array.from(word);
  const idx = findToneTargetIndex(chars);
  if (idx < 0) return null;
  const target = chars[idx];
  const info = CHAR_INFO.get(target);
  if (!info) return null;
  // Pressing same tone toggles/keeps cleanly; if already same tone, return null so raw key can pass if needed
  const nextTone = info.tone === tone ? 0 : tone;
  chars[idx] = withTone(target, nextTone);
  return chars.join('');
}

function transformShapeTelex(word: string, key: string): string | null {
  const lowerKey = key.toLowerCase();
  const chars = Array.from(word);
  if (lowerKey === 'd') {
    for (let i = chars.length - 1; i >= 0; i--) {
      if (chars[i] === 'd') {
        chars[i] = 'đ';
        return chars.join('');
      }
      if (chars[i] === 'D') {
        chars[i] = 'Đ';
        return chars.join('');
      }
    }
    return null;
  }

  const shapePairs: Record<string, Record<string, string>> = {
    a: { a: 'â' },
    e: { e: 'ê' },
    o: { o: 'ô' },
    w: { a: 'ă', o: 'ơ', u: 'ư' },
  };
  const map = shapePairs[lowerKey];
  if (!map) return null;

  for (let i = chars.length - 1; i >= 0; i--) {
    const info = CHAR_INFO.get(chars[i]);
    if (info && map[info.base]) {
      chars[i] = withBase(chars[i], map[info.base]);
      return chars.join('');
    }
  }
  return null;
}

function transformShapeVni(word: string, key: string): string | null {
  const chars = Array.from(word);
  if (key === '9') {
    for (let i = chars.length - 1; i >= 0; i--) {
      if (chars[i] === 'd') {
        chars[i] = 'đ';
        return chars.join('');
      }
      if (chars[i] === 'D') {
        chars[i] = 'Đ';
        return chars.join('');
      }
    }
    return null;
  }
  const map: Record<string, Record<string, string>> = {
    '6': { a: 'â', e: 'ê', o: 'ô' },
    '7': { o: 'ơ', u: 'ư' },
    '8': { a: 'ă' },
  };
  const rules = map[key];
  if (!rules) return null;
  for (let i = chars.length - 1; i >= 0; i--) {
    const info = CHAR_INFO.get(chars[i]);
    if (info && rules[info.base]) {
      chars[i] = withBase(chars[i], rules[info.base]);
      return chars.join('');
    }
  }
  return null;
}

/**
 * Computes updated Vietnamese text when a single character `nextValue` grows by 1 character at the end
 * (or at caret position `caret`), supporting both VNI and Telex.
 */
export function composeVietnameseInput(
  prevValue: string,
  nextValue: string,
  mode: 'vni' | 'telex',
  caret?: number | null
): { value: string; caret?: number } {
  if (nextValue.length !== prevValue.length + 1) {
    return { value: nextValue };
  }

  const pos = typeof caret === 'number' && caret > 0 && caret <= nextValue.length ? caret : nextValue.length;
  const typedChar = nextValue[pos - 1];
  const beforeChar = nextValue.slice(0, pos - 1);
  const afterCaret = nextValue.slice(pos);

  // Extract trailing alphabetic word before the typed key
  const match = beforeChar.match(/([a-zA-ZăâđêôơưĂÂĐÊÔƠƯáàảãạắằẳẵặấầẩẫậéèẻẽẹếềểễệíìỉĩịóòỏõọốồổỗộớờởỡợúùủũụứừửữựýỳỷỹỵ]{1,7})$/);
  if (!match) {
    return { value: nextValue };
  }

  const word = match[1];
  const prefix = beforeChar.slice(0, beforeChar.length - word.length);
  let transformed: string | null = null;

  if (mode === 'telex') {
    const toneMap: Record<string, number> = { s: 1, f: 2, r: 3, x: 4, j: 5, z: 0 };
    const low = typedChar.toLowerCase();
    if (low in toneMap) {
      transformed = applyTone(word, toneMap[low]);
    } else {
      transformed = transformShapeTelex(word, typedChar);
    }
  } else {
    const toneMap: Record<string, number> = { '1': 1, '2': 2, '3': 3, '4': 4, '5': 5, '0': 0 };
    if (typedChar in toneMap) {
      transformed = applyTone(word, toneMap[typedChar]);
    } else {
      transformed = transformShapeVni(word, typedChar);
    }
  }

  if (!transformed) {
    return { value: nextValue };
  }

  const composed = `${prefix}${transformed}${afterCaret}`;
  return {
    value: composed,
    caret: prefix.length + transformed.length,
  };
}
