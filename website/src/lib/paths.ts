export function getBasePath(): string {
  const base = import.meta.env.BASE_URL || '/';
  return base.endsWith('/') ? base : `${base}/`;
}

export function withBase(path: string): string {
  const base = getBasePath();
  const clean = path.replace(/^\/+/, '');
  return `${base}${clean}`;
}

export function getLocalePath(locale: 'en' | 'vi'): string {
  const base = getBasePath();
  return locale === 'en' ? base : `${base}vi/`;
}
