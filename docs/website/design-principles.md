# iDock Website — Design Preservation & Evolution Principles

> **Rule of Priority:** Design Evolution, **NOT** Full Redesign. Every UX, content, and layout enhancement on `website/` must strictly preserve iDock's visual identity and cardless editorial design system.

## 1. Philosophy
- **Design Preservation × Controlled Design Evolution × Product-first Marketing × Customer-focused UX**
- **Visual Identity:** *Premium Minimalism × Editorial Layout × Cardless Design × Modern Motion* (matching `website/DESIGN_SYSTEM.md`).

## 2. Mandatory Preservations (Immutable Baseline)
1. **Brand & Logo:** The iDock phone-glyph gradient icon (`var(--accent)` → `#004ea8` with emerald status dot) and wordmark `iDock` + dynamic release tag `[data-release-tag]`.
2. **Typography:** Self-hosted `Space Grotesk Variable` (`--font-sans`) for display/body and `Fira Code Variable` (`--font-mono`) for telemetry, commands, and shortcuts. Zero external font CDN calls.
3. **Color Tokens & Themes:** Dark theme default (`#080a0f` canvas, `#0e121a` elevated, `#f5f7fb` ink, `#006cd9`/`#4da3ff` accent, `#34d366` emerald) and Light theme (`#fafbfd` canvas, `#ffffff` elevated, `#0b0f17` ink, `#0066cc`/`#005bb8` accent, `#15803d` emerald), switched cleanly via `data-theme` with anti-FOUC boot.
4. **Cardless Editorial Structure:** Open whitespace (`py-16 sm:py-22`), 1px hairlines (`--divider`), asymmetric/balanced open grids (`max-w-6xl`), and functional-only bordered surfaces (download package cards, interactive laptop/phone/terminal stages, `<dialog>` modals, active segmented controls).
5. **Existing Functional Assets:** Interactive Hero Laptop Stage (`ControlHubWindow` + `FloatingPhoneWindow` + `MobileShowcaseStage`), 6 HiDPI real-app screenshots (`ProductShowcase`), PowerShell CLI simulator (`PowerShellShowcase`), 4-mode Compatibility Matrix modal (`CompatibilityDialog`), bilingual routing (`/` EN, `/vi/` VI), PWA manifests/service worker, and GitHub Release sync pipeline (`release/`).

## 3. Permitted Controlled Evolutions
- Clarifying customer-first messaging, value hierarchy, headings, and CTAs.
- Reordering, refining, or adding cardless editorial sections (e.g., Use Cases, Connectivity comparison strip, Privacy/Open Source trust strip, FAQ accordion, Final CTA) strictly inheriting existing CSS variables, typography scale, hairline dividers, and button variants.
- Fixing functional, hydration, accessibility, release-notes parsing, and responsive bugs.
- Refining reveal timing and focus states so content and CTAs are never hidden or delayed.

## 4. Prohibited Changes
- Changing core brand palette, fonts, logo, or switching to a generic boxed SaaS card template.
- Adding decorative glassmorphism blobs, extra badges/pills clutter, heavy parallax, or autoplay audio.
- Hardcoding release versions, sizes, or checksums in `website/src/`.
- Publishing unverified performance claims, unreleased features, or fake testimonials/counters.
- Automatically deploying to production or pushing Git tags.
