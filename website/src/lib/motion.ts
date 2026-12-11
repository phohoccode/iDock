/**
 * iDock Motion Design System — Shared Tokens
 * Keeps static Astro CSS transitions and interactive React islands aligned.
 */
export const MOTION = {
  duration: {
    micro: 140,
    fast: 220,
    standard: 340,
    showcase: 560,
  },
  easing: {
    outExpo: 'cubic-bezier(0.16, 1, 0.3, 1)',
    spring: 'cubic-bezier(0.34, 1.56, 0.64, 1)',
    standard: 'cubic-bezier(0.4, 0, 0.2, 1)',
  },
  spring: {
    stiffness: 380,
    damping: 30,
  },
  staggerMs: 65,
  revealDistancePx: 18,
} as const;

export function prefersReducedMotion(): boolean {
  if (typeof window === 'undefined') return false;
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}
