import type { NoteGroup, Release } from '../src/lib/release-data';

const groups: Partial<Record<string, NoteGroup>> = {
  'new features': 'features', 'features': 'features', 'tính năng mới': 'features',
  'experience improvements': 'improvements', 'improvements': 'improvements', 'cải thiện trải nghiệm': 'improvements', 'cải tiến': 'improvements',
  'bug fixes': 'fixes', 'fixed': 'fixes', 'sửa lỗi': 'fixes',
  'performance improvements': 'performance', 'performance': 'performance', 'cải thiện hiệu suất': 'performance', 'cải tiến & hiệu năng': 'performance',
  'important changes': 'important', 'thay đổi quan trọng': 'important',
};

function readableText(markdown: string): string {
  if (/[<>]/.test(markdown)) return '';
  return markdown.replace(/!?\[([^\]]*)\]\((?:[^()]|\([^()]*\))*\)/g, '$1')
    .replace(/\*\*([^*]+)\*\*|__([^_]+)__/g, '$1$2')
    .replace(/\*([^*]+)\*/g, '$1').trim();
}

// Only recognized editorial sections are eligible. The UI renders them as text.
export function parseNotes(body: string): Release['notes'] {
  const result: Release['notes'] = { en: {}, vi: {} };
  const source = body.slice(0, 100_000).replace(/<!--[\s\S]*?(?:-->|$)/g, '');
  const bilingual = /^##\s+(English|Tiếng Việt)\s*$/im.test(source);
  let locale: keyof typeof result | undefined;
  let group: NoteGroup | undefined;
  let fence: string | undefined;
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
      const title = readableText(heading[2]).toLowerCase();
      if (title === 'english' || title === 'tiếng việt') locale = title === 'english' ? 'en' : 'vi';
      else if (bilingual && heading[1].length <= 2) locale = undefined;
      group = Object.hasOwn(groups, title) ? groups[title] : undefined;
      if (!bilingual && group) locale = /[^\x00-\x7f]/.test(title) ? 'vi' : 'en';
      continue;
    }
    if (!locale || !group) continue;
    const bullet = line.match(/^\s*(?:[-*+]|\d+[.)])\s+(.+)$/);
    if (!bullet) continue;
    const item = readableText(bullet[1]);
    if (!item || item.length > 500 || /\x60|https?:\/\/|\b[0-9a-f]{7,40}\b|\b\w+::\w+|\b\w+_\w+\b/i.test(item)
      || /^(?:feat|fix|refactor|chore|perf|docs|ci|build|style|test|ui|ux|revert|add)(?:\([^)]*\))?!?:/i.test(item)) continue;
    const items = (result[locale][group] ??= []);
    if (items.length < 20 && !items.includes(item)) items.push(item);
  }
  return result;
}
