# iDock Website — Cardless Design System & Motion System

This document specifies the visual design tokens, cardless layout principles, motion choreography, and accessibility contracts used in `website/`.

---

## 1. Cardless Design Principles

**Philosophy:** *Premium Minimalism × Editorial Layout × Cardless Design × Modern Motion.*

Instead of wrapping every heading, stat, and paragraph inside bordered boxes, visual hierarchy is established through:
1. **Whitespace & vertical rhythm** (`py-24 sm:py-32` section cadence).
2. **Typographic scale & contrast** (self-hosted `Space Grotesk Variable` for display/body + `Fira Code Variable` for metrics, telemetry, and code).
3. **Subtle 1px hairlines** (`--divider`) separating editorial columns and rows.
4. **Asymmetric & alternating open grids** so product visuals breathe directly on the canvas.

### Allowed Functional Surfaces (Exceptions Only)
A bordered surface is permitted **only** when it carries functional meaning:
- Download package choices (`DownloadCenter.tsx` — 3 clear selection targets).
- Simulated / live application windows (3D Titanium iPhone Pro bezel, PowerShell CLI, `ratatui` TUI).
- Dialogs & modals (Compatibility Matrix, Full Changelog).
- Active interactive controls (segmented tab switcher, buttons).

### Card Elimination Audit (Before → After)
| Section | Removed Redundant Cards / Wrappers | Replacement Pattern |
| :--- | :--- | :--- |
| **Hero** | 4 KPI stat boxes + 1 outer desktop stage card + inner taskbar box | Open hairline 4-column metric strip + open CSS-perspective product stage with real Control Hub capture & Titanium iPhone Pro |
| **Interactive Showcase** | 1 outer showcase card + 1 Control Hub card + 3 nested sub-cards + 1 right stage box | Open 2-column Scroll-Driven Storytelling (left progressive chapters, sticky right floating iPhone Pro + hairline inline controls) |
| **Core Features** | 4 Bento feature cards | Alternating open editorial rows with hairline dividers & animated SVG schematics |
| **Performance Showcase** | 4 KPI boxes + 1 pipeline card wrapping 4 step boxes + 1 outer table card | Oversized open display counters + animated SVG signal line + horizontal hairline benchmark table with clip-path bars |
| **Rust Architecture** | 3 pillar cards + 1 workspace card wrapping 8 crate boxes | Open 3-column numbered typographic strip + open 2-column hairline crate index |
| **GUI / CLI / TUI** | 1 outer mode card + 4 GUI capture boxes + 1 image wrapper box + 5 CLI item boxes | Single open stage with shared-layout sliding tab indicator, hairline selectors, unobstructed HiDPI screenshot, and direct Terminal/TUI |
| **Getting Started** | 4 requirement boxes + 2 setup path cards + 1 shortcut card wrapping 8 mini-boxes | Open 4-column requirements strip + open 2-column numbered guides + open hairline keyboard shortcut index (modal kept) |
| **Download Center** | 1 OS detection banner box + 2 bottom cards (SHA-256 & Changelog) | Kept 3 functional download options; converted OS note, SHA-256 verification, and Changelog summary to open hairline columns |
| **Community** | 3 community cards + 1 bottom license bar box | Open 3-column editorial link strip with animated underline + hairline license row |

**Total decorative `surface-card` wrappers eliminated:** `15 → 0` (eliminating ~42 redundant boxes & nested borders across the DOM).

---

## 2. Visual & Typography Tokens (`src/styles/global.css`)

### Fonts (100% Self-Hosted, Zero External CDN)
- **Sans (`--font-sans`)**: `Space Grotesk Variable` (`300–700`, Latin + Vietnamese subsets via `@fontsource-variable/space-grotesk`).
- **Mono (`--font-mono`)**: `Fira Code Variable` (`400–700` via `@fontsource-variable/fira-code`, Vietnamese fallback to `Cascadia Code` / `Consolas`).
- **Coding Ligatures**: Enabled strictly via `.font-code-ligatures` on `<code>`, `<pre>`, PowerShell CLI, and `ratatui` TUI; disabled on standalone numeric telemetry.

### Contrast-Verified Color Palette (WCAG AA ≥ 4.5:1)
| Token | Dark Mode (Default) | Light Mode (`[data-theme="light"]`) |
| :--- | :--- | :--- |
| `--bg` | `#080a0f` | `#fafbfd` |
| `--bg-elevated` | `#0e121a` | `#ffffff` |
| `--text` | `#f5f7fb` | `#0b0f17` |
| `--text-secondary` | `#adb7cb` | `#435063` |
| `--text-muted` | `#8b96ab` | `#525f73` |
| `--accent` (CTA fills) | `#0077ed` | `#0066cc` |
| `--accent-text` (inline links/labels) | `#4da3ff` | `#005bb8` |
| `--emerald` | `#34d366` | `#15803d` |
| `--divider` | `rgba(255,255,255,0.075)` | `rgba(15,23,42,0.08)` |

### Uniform Control Heights
- Compact / Navbar / Inline Controls: `h-9` (`36px`)
- Modal / Secondary Action Buttons: `h-10` (`40px`) or `h-11` (`44px`)
- Primary Hero CTAs: `h-12` (`48px`)

---

## 3. Modern Motion System (`src/styles/motion.css` & `src/lib/motion.ts`)

### Standardized Animation Tokens
| Tier | Token | Duration | Typical Usage |
| :--- | :--- | :--- | :--- |
| **Micro** | `--motion-micro` | `140ms` | Button press (`scale(0.98)`), icon nudge, copy check |
| **Fast** | `--motion-fast` | `220ms` | Hover lift (`-1px`), link underline, modal backdrop |
| **Standard** | `--motion-standard` | `340ms` | Editorial slide reveals, modal panel entrance, tab content |
| **Showcase** | `--motion-showcase` | `560ms` | Mask reveal, 90° device rotation, clip-path bars, counters |

### Easings
- `--ease-out-expo`: `cubic-bezier(0.16, 1, 0.3, 1)` — crisp deceleration for reveals and device motion.
- `--ease-spring`: `cubic-bezier(0.34, 1.56, 0.64, 1)` — tactile spring for sliding tab indicators.
- `--ease-standard`: `cubic-bezier(0.4, 0, 0.2, 1)` — subtle color/opacity transitions.

### Selective Entrance Choreography (No Uniform Fade-Up)
- `data-reveal="mask"` — Clipped headline reveal (`clip-path: inset(0 0 100% 0)`).
- `data-reveal="slide-left"` / `slide-right` — Directional alternating feature reveals.
- `data-reveal="blur"` — Subtle `6px → 0` blur-to-sharp for oversized metrics and visual schematics.
- `data-reveal="clip"` — Horizontal reveal for benchmark latency bars.
- `data-svg-draw` — Vector `stroke-dashoffset` line drawing on feature schematics.
- `data-counter-target` — Real-value animated counters (`10.43 ms`, `0 / 0 / 0`, `~155 MiB`, `21.78 MiB`).

### Scroll-Driven Storytelling & Responsive Motion
- **Desktop (`>= 1024px`)**: Natural scroll `IntersectionObserver` drives sticky right-column Titanium iPhone Pro state across 4 chapters in `#showcase`, plus subtle rAF-throttled Hero perspective parallax and top scroll progress hairline. Zero scroll hijacking.
- **Tablet & Mobile (`< 1024px`)**: Shorter durations (`260ms / 380ms`), disabled 3D tilt/parallax, compact chapter pills instead of forced sticky lock.
- **`prefers-reduced-motion: reduce`**: Disables all transforms, parallax, counters, and pulse animations immediately; all content renders at full opacity and final verified numbers with zero delay.
