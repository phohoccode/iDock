# iDock Website

Official open-source product landing page, interactive showcase, and download center for **iDock**.

Built with **Astro 5 + React Islands + TypeScript + Tailwind CSS**, configured for **Cloudflare Workers with Static Assets** at root `/` (and compatible with GitHub Pages via `BASE_PATH=/iDock`).

## Features

- **Consumer-first & Progressive Disclosure**: Plain-language default experience with expandable `<details>` sections for advanced specs, lab benchmarks, and the 8-crate Rust workspace.
- **Bilingual static routes (SEO-first)**: `/` (English default), `/vi/` (Vietnamese), and `/404.html` with dynamic `robots.txt`, `sitemap-index.xml`, `canonical`, `hreflang`, Open Graph (`og-image.png`), and `SoftwareApplication` JSON-LD.
- **Dark-first + Light/Dark theme**: Synced with the real iDock Control Hub themes with anti-FOUC inline boot script.
- **Self-hosted Typography**: Bundled variable WOFF2 `@font-face` (`Space Grotesk Variable` 300–700 with full Vietnamese support + `Fira Code Variable` 400–700) — zero external CDN requests.
- **Interactive Product Showcase**: Scroll-driven storytelling paired with a browser-runnable Windows 11 + Control Hub + 3D Titanium iPhone Pro simulation.
- **Live GitHub Releases Download Center**: Cloudflare Workers reads the public latest release from `phohoccode/iDock` and serves one snapshot for the full page. Static assets remain on the existing Workers deployment.

## UI controls and demo assets

Interactive controls use UI SDK React primitives and local CSS in `src/components/ui/`. Navigation and download links use plain HTML anchors.

The simulated Control Hub uses the page language for **Auto**. The language picker only changes the simulated app. Drag and drop works with sample items and never reads local files.

To refresh the gallery, run the native `capture_readme_screenshots` test from the repository root once per language with `IDOCK_LANG=vi` and `IDOCK_LANG=en`. Set `IDOCK_SCREENSHOT_DIR` to separate temporary directories. Copy the reviewed `control-hub-*.png` files to `docs/screenshots/` for Vietnamese and `docs/screenshots/en/` for English. Both galleries share the floating phone image. Run `npm run build` in `website/` to generate previews, then run `npm test`.

## Local Development

```powershell
cd website
npm install
npm run dev
```

Open `http://localhost:4321/` (or `http://localhost:4321/vi/`).
Astro dev serves `/api/release/` locally using the shared release service and an in-memory cache.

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
$env:PUBLIC_RELEASE_API_URL = "https://<worker>.<subdomain>.workers.dev/api/release"
npm run build
```

Set the `PUBLIC_RELEASE_API_URL` repository variable to the deployed Worker endpoint for the GitHub Pages workflow. An unset endpoint leaves the official GitHub Releases links available. The Cloudflare site uses the same-origin endpoint automatically. Use `npm run preview:cf` to try runtime data locally.

## Release notes and synchronization

Before dispatching a release, review `docs/release-notes/<tag>.md` in the tagged source. Use `## English` and `## Tiếng Việt`, then only the groups that apply. Use Markdown bullets and describe what users can see or do. Keep both languages aligned.

| English headings (H3) | Vietnamese headings (H3) |
| --- | --- |
| New features | Tính năng mới |
| Experience improvements | Cải thiện trải nghiệm |
| Bug fixes | Sửa lỗi |
| Performance improvements | Cải thiện hiệu suất |
| Important changes | Thay đổi quan trọng |

The existing candidate job adds those notes and the checksum list to the GitHub release body. Without a reviewed notes file, it emits package information. Older releases without suitable notes link to GitHub. The artifact manifest records package roles for future filename changes. Release approval and publication still use the existing workflow.

The Worker checks GitHub after 10 minutes of cache freshness, using an ETag where possible. Temporary failures use the most recent snapshot for up to 24 hours if it is still in the edge cache. A confirmed removal replaces the snapshot. Requests retry after at least one minute following an error, or later when GitHub sets a rate-limit deadline. Cloudflare's Cache API is local to each data center, and concurrent refreshes within a Worker isolate share one request. Run `npm test` for offline release fixtures.

## Regenerating the Open Graph Image

```powershell
node scripts/generate-og.mjs
```
