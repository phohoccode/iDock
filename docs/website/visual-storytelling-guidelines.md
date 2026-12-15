# iDock Website — Visual Storytelling Guidelines

> **Principle:** Let real product captures, interactive controls, visual flow diagrams, and purposeful icons replace walls of explanatory prose.

## 1. Visual-First Patterns Used Across Sections
1. **Hero Interactive Stage (`HeroLaptopStage`):** Demonstrates Windows Control Hub + floating Titanium iPhone Pro side-by-side — clicking, Vietnamese typing, PC audio volume, 90° rotation, and USB/Wi-Fi switching directly on screen instead of explaining them in paragraphs.
2. **Capabilities Iconography & Visual Triggers (`CoreFeatures.astro`):** Each capability uses a single purposeful Lucide/SVG glyph (Monitor, MousePointer/Keyboard, Volume, Images, FolderSync, Cable/Wifi), a compact mode-scope tag, and a direct visual jump (`Try in demo ↑` or `See real capture ↓`).
3. **Visual Connectivity Diagram (`#connectivity`):** Clean hairline flow diagrams (`iPhone ── USB ──▶ Windows`, `iPhone ◌ Wi-Fi ◌▶ Windows`, `iPhone ◌ AirPlay ◌▶ Windows`) paired with concise check icons so users grasp USB vs Wi-Fi vs AirPlay in 3 seconds without reading paragraphs.
4. **Real App Gallery (`ProductShowcase.tsx`):** 6 uncropped HiDPI captures (`Control Hub`, `4-Column Photo Grid`, `iDock Folder`, `8-Layer Diagnostics`, `Settings`, `Floating iPhone Pro`) occupy the dominant 7-column visual stage with minimal 1-line captions.
5. **Tabbed Visual 3-Step Setup (`GettingStarted.tsx`):** Clean numbered horizontal 3-step path (`01 → 02 → 03`) with a 2-mode pill toggle (`Full Control` | `AirPlay 10s`) eliminates dual-column text walls and lets customers follow their chosen path visually.
6. **Single-Focus Download Stage (`DownloadCenter.tsx`):** Highlights one unmistakable recommended installer card (version, date, size, OS badge, primary CTA) while cleanly tucking Portable ZIP, Single EXE, What's New, and SHA-256 into expandable controls.

## 2. Anti-Clutter Guardrails
- No stock photography, fake app screens, or decorative background blobs.
- No replacing paragraphs with 6+ noisy pills/badges per card.
- Preserve exact cardless editorial whitespace and hairline dividers (`--divider`).
