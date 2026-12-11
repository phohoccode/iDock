# iDock Website

Official open-source product landing page, interactive showcase, and download center for **iDock**.

Built with **Astro 5 + React Islands + TypeScript + Tailwind CSS**, configured for **Cloudflare Workers with Static Assets** at root `/` (and compatible with GitHub Pages via `BASE_PATH=/iDock`).

## Features

- **Consumer-first & Progressive Disclosure**: Plain-language default experience with expandable `<details>` sections for advanced specs, lab benchmarks, and the 8-crate Rust workspace.
- **Bilingual static routes (SEO-first)**: `/` (English default), `/vi/` (Vietnamese), and `/404.html` with dynamic `robots.txt`, `sitemap-index.xml`, `canonical`, `hreflang`, Open Graph (`og-image.png`), and `SoftwareApplication` JSON-LD.
- **Dark-first + Light/Dark theme**: Synced with the real iDock Control Hub themes with anti-FOUC inline boot script.
- **Self-hosted Typography**: Bundled variable WOFF2 `@font-face` (`Space Grotesk Variable` 300–700 with full Vietnamese support + `Fira Code Variable` 400–700) — zero external CDN requests.
- **Interactive Product Showcase**: Scroll-driven storytelling paired with a browser-runnable Windows 11 + Control Hub + 3D Titanium iPhone Pro simulation.
- **Live GitHub Releases Download Center**: Fetches latest release assets from `phohoccode/iDock` with build-time fallback parsed from `../Cargo.toml` and `../CHANGELOG.md`.

## Local Development

```powershell
cd website
npm install
npm run dev
```

Open `http://localhost:4321/` (or `http://localhost:4321/vi/`).

To preview locally with the Cloudflare Workers runtime (`wrangler dev`):

```powershell
npm run build
npm run preview:cf
```

## Deploying to Cloudflare Workers (Static Assets · Git Integration)

Recommended setup via **Cloudflare Dashboard → Workers & Pages → Create → Import a repository**:

1. Connect `phohoccode/iDock`.
2. Configure **Build settings**:
   - **Root directory**: `website`
   - **Build command**: `npm run build`
   - **Deploy command**: `npx wrangler deploy`
3. *(Optional)* Under **Build variables**, set `SITE_URL` to your `https://<worker>.<subdomain>.workers.dev` or custom domain URL so `canonical`, `og:image`, and `robots.txt` match your exact production origin.

### Manual CLI Deploy / Dry Run

```powershell
cd website
npm run build
npm run cf:dry-run
npm run deploy
```

## Building for GitHub Pages (`/iDock/`)

```powershell
$env:SITE_URL = "https://phohoccode.github.io"
$env:BASE_PATH = "/iDock"
npm run build
```

## Regenerating the Open Graph Image

```powershell
node scripts/generate-og.mjs
```
