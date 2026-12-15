# iDock Website — Design System Specification

> Consolidated reference auditing and standardizing tokens, components, and interaction states in `website/src/`. Companion to `website/DESIGN_SYSTEM.md`.

## 1. Preserved Core Tokens (`website/src/styles/global.css`)

| Category | Token | Dark Value | Light Value | Status |
| :--- | :--- | :--- | :--- | :--- |
| Canvas | `--bg` | `#080a0f` | `#fafbfd` | Preserved |
| Surface (Elevated) | `--bg-elevated` | `#0e121a` | `#ffffff` | Preserved |
| Surface (Subtle Fill) | `--bg-surface` / `--bg-subtle` | `#121722` / `rgba(255,255,255,0.045)` | `#f2f5fa` / `rgba(15,23,42,0.04)` | Preserved |
| Sticky Glass | `--bg-glass` | `rgba(8,10,15,0.82)` | `rgba(250,251,253,0.86)` | Preserved |
| Hairlines & Borders | `--divider` / `--border` / `--border-strong` | `0.075` / `0.08` / `0.16` white | `0.08` / `0.09` / `0.17` slate-900 | Preserved |
| Typography Ink | `--text` / `--text-secondary` / `--text-muted` | `#f5f7fb` / `#adb7cb` / `#94a0b5` | `#0b0f17` / `#435063` / `#525f73` | Preserved (AA ≥ 4.5:1) |
| Primary Accent | `--accent` / `--accent-text` / `--accent-hover` | `#006cd9` / `#4da3ff` / `#0077ed` | `#0066cc` / `#005bb8` / `#0052a3` | Preserved |
| Semantic Positive | `--emerald` / `--emerald-soft` | `#34d366` / `rgba(52,211,102,0.13)` | `#15803d` / `rgba(21,128,61,0.1)` | Preserved |
| Semantic Caution | `--amber` / `--amber-soft` | `#f5b942` / `rgba(245,185,66,0.14)` | `#c27803` / `rgba(217,119,6,0.12)` | Preserved |

## 2. Typography & Heading Hierarchy

| Role | Classes | Usage Rule |
| :--- | :--- | :--- |
| Page H1 | `text-4xl font-semibold tracking-[-0.04em] sm:text-6xl lg:text-[72px] lg:leading-[1.03]` | Strictly one `<h1>` per page (Hero). |
| Section Eyebrow | `mb-3 text-xs font-semibold uppercase tracking-[0.14em]` (`var(--accent-text)`) | Concise 2–4 word section label. |
| Section H2 | `text-3xl font-semibold tracking-tight sm:text-5xl sm:leading-[1.08]` | One primary customer benefit per section. |
| Sub-H3 | `text-xl font-semibold tracking-tight sm:text-2xl` (or `text-lg` in compact columns) | Scannable item headings. |
| Body Copy | `text-sm leading-relaxed sm:text-base` (`var(--text-secondary)`) | Plain language, short paragraphs. |
| Monospace / Keys | `font-mono tabular-nums` | Live versions, metrics, commands, `<kbd>` shortcuts. |

## 3. Standardized Control Heights & Interactive States
- **Header & Inline Controls:** `h-9` (`36px`) desktop; minimum `44px` tap target on mobile interactive triggers.
- **Secondary / Dialog / Card Action Buttons:** `h-10` (`40px`) or `h-11` (`44px`).
- **Primary Hero / Final CTAs:** `h-12` (`48px`).
- **Focus Visibility (Standardized):** All interactive elements (`a`, `button`, `summary`, scrollable `region`) use a consistent high-contrast `:focus-visible` ring (`outline: 2px solid var(--accent-text); outline-offset: 2px;`). Zero `focus:outline-none` without a `:focus-visible` replacement.
- **Anchor Offset:** Every section with an `id` uses `scroll-mt-20` (80px) to clear the 64px (`h-16`) sticky header cleanly.

## 4. Motion Tokens (`website/src/styles/motion.css`)
- `--motion-micro: 140ms`, `--motion-fast: 220ms`, `--motion-standard: 340ms`, `--motion-showcase: 560ms`.
- GPU-only (`transform`, `opacity`), strict `@media (prefers-reduced-motion: reduce)` override.
- **Standardized Reveal Contract:** Reveals never delay CTA interaction or leave sections invisible on anchor/programmatic jumps (immediate reveal on hash/anchor navigation + generous IntersectionObserver margin + capped stagger delays).

## 5. Component Standardization Log
- **Preserved:** `Navbar.astro`, `Hero.astro`, `HeroLaptopStage.tsx` (and subcomponents), `CoreFeatures.astro`, `Performance.astro`, `ModesShowcase.tsx`, `ProductShowcase.tsx`, `PowerShellShowcase.tsx`, `GettingStarted.tsx`, `CompatibilityDialog.tsx`, `DownloadCenter.tsx`, `Footer.astro`.
- **Standardized / Fixed:**
  - Moved `#hero-product-stage` parallax host out of React island into `Hero.astro` to eliminate React hydration mismatch.
  - Added global `:focus-visible` baseline and skip-to-content link in `BaseLayout.astro`.
  - Fixed `DownloadCenter.tsx` mid-number size wrapping (`whitespace-nowrap` on size badge) and added mobile Share/Copy Link flow.
  - Added simulation disclosure & Reset button to `HeroLaptopStage.tsx`.
- **New Cardless Editorial Components (strictly inheriting existing tokens):**
  - `UseCases.astro` — Real-world customer scenarios in open hairline grid (`#use-cases`).
  - `FaqSection.astro` — Native keyboard-accessible `<details>` FAQ accordion (`#faq`).
