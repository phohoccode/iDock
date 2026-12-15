import type { NoteGroup, Release } from '../src/lib/release-data';

const groups: Partial<Record<string, NoteGroup>> = {
  'new features': 'features',
  'features': 'features',
  'tính năng mới': 'features',
  'experience improvements': 'improvements',
  'improvements': 'improvements',
  'cải thiện trải nghiệm': 'improvements',
  'cải tiến': 'improvements',
  'bug fixes': 'fixes',
  'fixed': 'fixes',
  'sửa lỗi': 'fixes',
  'performance improvements': 'performance',
  'performance & ux improvements': 'performance',
  'performance and ux improvements': 'performance',
  'performance': 'performance',
  'cải thiện hiệu suất': 'performance',
  'cải thiện hiệu suất & trải nghiệm': 'performance',
  'cải tiến & hiệu năng': 'performance',
  'important changes': 'important',
  'thay đổi quan trọng': 'important',
};

function readableText(markdown: string): string {
  if (/[<>]/.test(markdown)) return '';
  return markdown
    .replace(/!?\[([^\]]*)\]\((?:[^()]|\([^()]*\))*\)/g, '$1')
    .replace(/`([^`]+)`/g, '$1')
    .replace(/\*\*([^*]+)\*\*|__([^_]+)__/g, '$1$2')
    .replace(/\*([^*]+)\*/g, '$1')
    .replace(/\s+/g, ' ')
    .trim();
}

function isEligibleItem(item: string): boolean {
  if (!item || item.length > 500) return false;
  if (/https?:\/\/|\b[0-9a-f]{7,40}\b|\b\w+::\w+|\b\w+_\w+\b/i.test(item)) return false;
  if (/^(?:feat|fix|refactor|chore|perf|docs|ci|build|style|test|ui|ux|revert|add)(?:\([^)]*\))?!?:/i.test(item)) return false;
  return true;
}

// Only recognized editorial sections are eligible. The UI renders them as plain text.
export function parseNotes(body: string): Release['notes'] {
  const result: Release['notes'] = { en: {}, vi: {} };
  const source = body.slice(0, 100_000).replace(/<!--[\s\S]*?(?:-->|$)/g, '');
  const bilingual = /^##\s+(English|Tiếng Việt)\s*$/im.test(source);
  let locale: keyof typeof result | undefined;
  let group: NoteGroup | undefined;
  let fence: string | undefined;
  let pendingParent: { prefix: string; used: boolean } | undefined;

  function flushPendingParent() {
    if (pendingParent && !pendingParent.used && locale && group) {
      const cleaned = pendingParent.prefix.replace(/:\s*$/, '').trim();
      if (isEligibleItem(cleaned)) {
        const items = (result[locale][group] ??= []);
        if (items.length < 20 && !items.includes(cleaned)) items.push(cleaned);
      }
    }
    pendingParent = undefined;
  }

  for (const line of source.split(/[\r\n]+/)) {
    const marker = line.match(/^\s*(\x60{3,}|~{3,})/);
    if (marker) {
      if (!fence) fence = marker[1][0];
      else if (fence === marker[1][0]) fence = undefined;
      continue;
    }
    if (fence) continue;
    const heading = line.match(/^\s{0,3}(#{1,6})\s+(.+?)\s*#*\s*$/);
    if (heading) {
      flushPendingParent();
      const title = readableText(heading[2]).toLowerCase();
      if (title === 'english' || title === 'tiếng việt') locale = title === 'english' ? 'en' : 'vi';
      else if (bilingual && heading[1].length <= 2) locale = undefined;
      group = Object.hasOwn(groups, title) ? groups[title] : undefined;
      if (!bilingual && group) locale = /[^\x00-\x7f]/.test(title) ? 'vi' : 'en';
      continue;
    }
    if (!locale || !group) continue;
    const bullet = line.match(/^(\s*)(?:[-*+]|\d+[.)])\s+(.+)$/);
    if (!bullet) continue;
    const indent = bullet[1].length;
    const item = readableText(bullet[2]);
    if (!isEligibleItem(item)) continue;

    if (indent === 0) {
      flushPendingParent();
      if (item.endsWith(':')) {
        pendingParent = { prefix: item, used: false };
        continue;
      }
      const items = (result[locale][group] ??= []);
      if (items.length < 20 && !items.includes(item)) items.push(item);
      continue;
    }

    // Indented sub-bullet: attach to parent heading context when present
    const combined = pendingParent ? `${pendingParent.prefix} ${item}` : item;
    if (pendingParent) pendingParent.used = true;
    const finalItem = combined.length <= 500 ? combined : item;
    const items = (result[locale][group] ??= []);
    if (items.length < 20 && !items.includes(finalItem)) items.push(finalItem);
  }
  flushPendingParent();
  return result;
}
