import { useEffect, useRef, useState, type MouseEvent } from 'react';
import { Menu, Moon, Sun, X } from 'lucide-react';
import { GlassButton } from '@/components/liquid-glass/glass-button';
import {
  getActiveSiteTheme,
  prefetchLocalePage,
  preloadSweep,
  triggerLocaleSweep,
  triggerThemeSweep,
  type SiteTheme,
} from '@/lib/liquid-sweep';

interface Props {
  alternateHref: string;
  langSwitchAria: string;
  langSwitchLabel: string;
  themeToggleAria: string;
  githubUrl: string;
  githubAria: string;
  downloadHref: string;
  downloadCta: string;
  menuAria: string;
}

export default function NavbarActions({
  alternateHref,
  langSwitchAria,
  langSwitchLabel,
  themeToggleAria,
  githubUrl,
  githubAria,
  downloadHref,
  downloadCta,
  menuAria,
}: Props) {
  const [theme, setTheme] = useState<SiteTheme>('dark');
  const [menuOpen, setMenuOpen] = useState(false);
  const themeBtnRef = useRef<HTMLButtonElement>(null);
  const langLinkRef = useRef<HTMLAnchorElement>(null);
  const menuBtnRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    setTheme(getActiveSiteTheme());
    const onTheme = (event: Event) => {
      const detail = (event as CustomEvent<SiteTheme>).detail;
      if (detail === 'dark' || detail === 'light') {
        setTheme(detail);
      } else {
        setTheme(getActiveSiteTheme());
      }
    };
    window.addEventListener('idock:theme-change', onTheme);
    return () => window.removeEventListener('idock:theme-change', onTheme);
  }, []);

  useEffect(() => {
    const mobileMenu = document.getElementById('mobile-menu');
    if (!mobileMenu) return;
    mobileMenu.classList.toggle('hidden', !menuOpen);
    if (!menuOpen) return;

    const close = (restoreFocus: boolean) => {
      setMenuOpen(false);
      if (restoreFocus) menuBtnRef.current?.focus();
    };
    const onLinkClick = () => close(false);
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') close(true);
    };
    const onDocPointerDown = (event: PointerEvent) => {
      const header = menuBtnRef.current?.closest('header');
      if (!header || event.composedPath().includes(header)) return;
      if (event.target instanceof Node && !header.contains(event.target)) {
        close(false);
      }
    };
    const links = Array.from(mobileMenu.querySelectorAll('a'));
    links.forEach((link) => link.addEventListener('click', onLinkClick));
    document.addEventListener('keydown', onKeyDown);
    document.addEventListener('pointerdown', onDocPointerDown);
    return () => {
      links.forEach((link) => link.removeEventListener('click', onLinkClick));
      document.removeEventListener('keydown', onKeyDown);
      document.removeEventListener('pointerdown', onDocPointerDown);
    };
  }, [menuOpen]);

  const onToggleTheme = () => {
    const current = getActiveSiteTheme();
    const next: SiteTheme = current === 'dark' ? 'light' : 'dark';
    setTheme(next);
    triggerThemeSweep(themeBtnRef.current, next);
  };

  const onSwitchLocale = (event: MouseEvent<HTMLAnchorElement>) => {
    if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey || event.button !== 0) {
      return;
    }
    event.preventDefault();
    triggerLocaleSweep(langLinkRef.current, alternateHref);
  };

  const warmThemeSweep = () => {
    void preloadSweep(themeBtnRef.current, 'center');
  };

  const warmLocaleSweep = () => {
    void preloadSweep(langLinkRef.current, 'right');
    void prefetchLocalePage(alternateHref);
  };

  return (
    <>
      <GlassButton
        asChild
        material="tinted"
        size="sm"
        pull={false}
        className="h-9 min-w-[36px] rounded-xl border border-black/8 bg-[#e8eef7] px-2 font-mono text-xs text-slate-900 sm:min-w-[38px] sm:px-2.5 dark:border-white/12 dark:bg-[#171e2c] dark:text-slate-100"
      >
        <a
          ref={langLinkRef}
          href={alternateHref}
          title={langSwitchAria}
          aria-label={langSwitchAria}
          onPointerEnter={warmLocaleSweep}
          onFocus={warmLocaleSweep}
          onClick={onSwitchLocale}
        >
          {langSwitchLabel}
        </a>
      </GlassButton>

      <GlassButton
        ref={themeBtnRef}
        material="tinted"
        size="sm"
        pull={false}
        aria-label={themeToggleAria}
        onPointerEnter={warmThemeSweep}
        onFocus={warmThemeSweep}
        onClick={onToggleTheme}
        className="h-9 w-9 rounded-xl border border-black/8 bg-[#e8eef7] px-0 text-slate-900 dark:border-white/12 dark:bg-[#171e2c] dark:text-slate-100"
      >
        {theme === 'dark' ? (
          <Sun className="h-4 w-4" aria-hidden="true" />
        ) : (
          <Moon className="h-4 w-4" aria-hidden="true" />
        )}
      </GlassButton>

      <span className="hidden sm:inline-flex">
        <GlassButton
          asChild
          material="tinted"
          size="sm"
          pull={false}
          className="h-9 w-9 rounded-xl border border-black/8 bg-[#e8eef7] px-0 text-slate-900 dark:border-white/12 dark:bg-[#171e2c] dark:text-slate-100"
        >
          <a href={githubUrl} target="_blank" rel="noopener noreferrer" aria-label={githubAria}>
            <svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
              <path d="M12 .5C5.65.5.5 5.65.5 12c0 5.08 3.29 9.39 7.86 10.91.57.1.78-.25.78-.55 0-.27-.01-1.16-.02-2.1-3.2.69-3.87-1.36-3.87-1.36-.52-1.33-1.28-1.68-1.28-1.68-1.05-.72.08-.7.08-.7 1.16.08 1.77 1.19 1.77 1.19 1.03 1.76 2.7 1.25 3.36.96.1-.75.4-1.25.73-1.54-2.55-.29-5.24-1.28-5.24-5.68 0-1.26.45-2.29 1.19-3.09-.12-.29-.52-1.46.11-3.05 0 0 .97-.31 3.18 1.18a11.1 11.1 0 0 1 5.79 0c2.2-1.49 3.17-1.18 3.17-1.18.63 1.59.23 2.76.11 3.05.74.8 1.19 1.83 1.19 3.09 0 4.41-2.69 5.39-5.26 5.67.41.36.78 1.06.78 2.14 0 1.54-.01 2.79-.01 3.17 0 .31.21.66.79.55A11.51 11.51 0 0 0 23.5 12C23.5 5.65 18.35.5 12 .5Z" />
            </svg>
          </a>
        </GlassButton>
      </span>

      <GlassButton
        asChild
        material="tinted"
        size="sm"
        className="h-9 rounded-xl bg-[var(--accent)] px-3 text-xs font-semibold text-white sm:px-4"
      >
        <a href={downloadHref} aria-label={downloadCta}>
          {downloadCta}
        </a>
      </GlassButton>

      <span className="inline-flex lg:hidden">
        <GlassButton
          ref={menuBtnRef}
          id="mobile-menu-toggle"
          material="tinted"
          size="sm"
          pull={false}
          aria-expanded={menuOpen}
          aria-controls="mobile-menu"
          aria-label={menuAria}
          onClick={() => setMenuOpen((prev) => !prev)}
          className="h-9 w-9 rounded-xl border border-black/8 bg-[#e8eef7] px-0 text-slate-900 dark:border-white/12 dark:bg-[#171e2c] dark:text-slate-100"
        >
          {menuOpen ? (
            <X className="h-4 w-4" aria-hidden="true" />
          ) : (
            <Menu className="h-4 w-4" aria-hidden="true" />
          )}
        </GlassButton>
      </span>
    </>
  );
}
