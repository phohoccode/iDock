export function getActiveSiteTheme(): SiteTheme {
  if (typeof document === 'undefined') return 'dark';
  return document.documentElement.getAttribute('data-theme') === 'light' ? 'light' : 'dark';
}

export type SiteTheme = 'dark' | 'light';

export function applySiteTheme(next: SiteTheme): void {
  document.documentElement.setAttribute('data-theme', next);
  try {
    localStorage.setItem('idock-theme', next);
  } catch {
    // Storage may be restricted in private browsing.
  }
  const meta = document.querySelector('meta[name="theme-color"]');
  if (meta) {
    meta.setAttribute('content', next === 'light' ? '#fafbfd' : '#080a0f');
  }
  document.querySelectorAll<HTMLElement>('[data-theme-icon="sun"]').forEach((el) => {
    el.style.display = next === 'dark' ? 'block' : 'none';
  });
  document.querySelectorAll<HTMLElement>('[data-theme-icon="moon"]').forEach((el) => {
    el.style.display = next === 'light' ? 'block' : 'none';
  });
  window.dispatchEvent(new CustomEvent<SiteTheme>('idock:theme-change', { detail: next }));
}
