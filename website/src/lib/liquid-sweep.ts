import type { SweepFrom, SweepWave } from '@/components/liquid-glass/glass-sweep';
import type { GlassActionSweep } from '@/components/liquid-glass/glass-action-button';

type SweepModule = typeof import('@/components/liquid-glass/glass-sweep');

let sweepModulePromise: Promise<SweepModule> | null = null;
let loadedSweepModule: SweepModule | null = null;
let sweepWarmed = false;
const prefetchedUrls = new Map<string, Promise<void>>();

/**
 * Brand-calibrated iDock Liquid Glass Sweep palettes (deep -> vivid -> light -> pale crest),
 * aligned with iDock's Apple Blue (#006cd9 / #4da3ff) and Emerald (#34d366) design tokens.
 */
export const IDOCK_SWEEP_DARK = ['#004ea8', '#006cd9', '#4da3ff', '#34d366'] as const;
export const IDOCK_SWEEP_LIGHT = ['#0052a3', '#0066cc', '#38bdf8', '#22c55e'] as const;

function isCompactViewport(): boolean {
  return typeof window !== 'undefined' && window.innerWidth < 768;
}

/** Apple-subtle, snappy Zero-drawDom WebGL2 wave presets (~520–720 ms, adaptive mobile particles). */
function getThemeWave(): SweepWave {
  return {
    anticipation: 0,
    travel: 0.95,
    linger: 0.14,
    rimFade: 0.3,
    hairlineLinger: 0.1,
    hairlineFade: 0.16,
    strength: 0.82,
    rimStrength: 0.44,
    lead: 72,
    tail: 155,
    particleCount: isCompactViewport() ? 18 : 34,
    particleLife: 0.6,
  };
}

function getLocaleWave(): SweepWave {
  return {
    anticipation: 0,
    travel: 0.72,
    linger: 0.12,
    rimFade: 0.26,
    hairlineLinger: 0.08,
    hairlineFade: 0.14,
    strength: 0.8,
    rimStrength: 0.42,
    lead: 68,
    tail: 145,
    particleCount: isCompactViewport() ? 16 : 30,
    particleLife: 0.5,
  };
}

function getDownloadWave(): SweepWave {
  return {
    anticipation: 0.04,
    travel: 1.05,
    linger: 0.16,
    rimFade: 0.34,
    hairlineLinger: 0.12,
    hairlineFade: 0.18,
    strength: 0.84,
    rimStrength: 0.48,
    lead: 76,
    tail: 165,
    particleCount: isCompactViewport() ? 18 : 38,
    particleLife: 0.66,
  };
}

/**
 * Lazily loads the WebGL2 Sweep engine on demand and pre-warms its WebGL2 wave shaders
 * during idle time (without touching `drawDom`) so the very first click has < 2 ms latency.
 */
export async function preloadSweep(triggerEl?: Element | null, from: SweepFrom = 'center'): Promise<SweepModule> {
  if (!sweepModulePromise) {
    sweepModulePromise = import('@/components/liquid-glass/glass-sweep').then((mod) => {
      loadedSweepModule = mod;
      return mod;
    });
  }
  const mod = await sweepModulePromise;
  if (!sweepWarmed && typeof window !== 'undefined') {
    sweepWarmed = true;
    mod.warmSweep(triggerEl ?? undefined, from, { lean: false });
  }
  return mod;
}

/**
 * Silently prefetches the alternate locale HTML on hover/focus so clicking EN <-> VI feels instant.
 */
export function prefetchLocalePage(href: string): Promise<void> {
  if (typeof window === 'undefined') return Promise.resolve();
  let pending = prefetchedUrls.get(href);
  if (!pending) {
    pending = fetch(href, { credentials: 'same-origin' })
      .then(() => undefined)
      .catch(() => undefined);
    prefetchedUrls.set(href, pending);
  }
  return pending;
}

function runWithSweep(callback: (mod: SweepModule) => boolean, fallback: () => void): void {
  if (loadedSweepModule) {
    if (!callback(loadedSweepModule)) fallback();
    return;
  }
  void preloadSweep()
    .then((mod) => {
      if (!callback(mod)) fallback();
    })
    .catch(() => {
      fallback();
    });
}

export function getActiveSiteTheme(): SiteTheme {
  if (typeof document === 'undefined') return 'dark';
  return document.documentElement.getAttribute('data-theme') === 'light' ? 'light' : 'dark';
}

export function getIdockSweepColors(theme: SiteTheme = getActiveSiteTheme()): readonly string[] {
  return theme === 'light' ? IDOCK_SWEEP_LIGHT : IDOCK_SWEEP_DARK;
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

/**
 * Switches Dark <-> Light theme behind a Zero-drawDom (~600 ms) WebGL2 luminous wave expanding
 * directly over Chrome's native View Transition snapshots (< 2 ms click latency, 60 FPS).
 */
export function triggerThemeSweep(triggerEl: Element | null, next: SiteTheme): void {
  const apply = () => applySiteTheme(next);
  if (!triggerEl) {
    apply();
    return;
  }
  runWithSweep(
    ({ sweepFrom, sweepPage }) =>
      sweepPage({
        ...sweepFrom(triggerEl, 'center'),
        from: 'center',
        under: null,
        colors: getIdockSweepColors(next),
        work: Promise.resolve(),
        change: apply,
        tune: {
          capture: false,
          gather: 0,
          hold: 0,
          strike: 0,
          snap: 0,
          letGo: 0,
          run: 580,
          wave: getThemeWave(),
        },
      }),
    apply,
  );
}

/**
 * Plays a crisp Zero-drawDom (~280 ms pre-nav) brand-coloured luminous wave when switching between
 * English (/) and Vietnamese (/vi/), using hover-prefetched HTML so navigation feels instant.
 */
export function triggerLocaleSweep(triggerEl: Element | null, href: string): void {
  const navigate = () => {
    window.location.assign(href);
  };
  if (!triggerEl) {
    navigate();
    return;
  }
  const prefetch = Promise.race([
    prefetchLocalePage(href),
    new Promise<void>((resolve) => window.setTimeout(resolve, 40)),
  ]);
  runWithSweep(
    ({ sweepFrom, sweepPage }) =>
      sweepPage({
        ...sweepFrom(triggerEl, 'right'),
        from: 'right',
        colors: getIdockSweepColors(),
        work: prefetch,
        change: () => {
          window.setTimeout(navigate, 280);
        },
        tune: {
          capture: false,
          gather: 0,
          hold: 0,
          strike: 0,
          snap: 0,
          letGo: 0,
          run: 480,
          wave: getLocaleWave(),
        },
      }),
    navigate,
  );
}

/**
 * Reusable snappy Zero-drawDom (~660 ms) `sweep` prop config for `GlassActionButton` download CTAs.
 */
export function createDownloadSweep(
  change: () => unknown,
  from: SweepFrom = 'center',
): GlassActionSweep {
  return {
    from,
    colors: getIdockSweepColors(),
    change,
    tune: {
      capture: false,
      gather: 0,
      hold: 0,
      strike: 0,
      snap: 0,
      letGo: 140,
      run: 650,
      wave: getDownloadWave(),
    },
  };
}
