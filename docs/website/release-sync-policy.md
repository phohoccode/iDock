# iDock Website — Automated Release Content Synchronization Policy

## 1. Authoritative Data Sources
1. **Live Release Metadata:** GitHub Releases API (`/repos/phohoccode/iDock/releases/latest`) with automatic fallback to `github.com/.../releases/latest` redirect + `artifact-manifest.json` + `SHA256SUMS.txt` + `RELEASE_NOTES.md` (`website/release/github.ts`).
2. **Build-Time Cold-Start Snapshot:** `website/scripts/sync-release.mjs` updates `website/release/fallback.ts` during `npm run build`, providing instant last-known-good stable metadata if live API calls fail or are rate-limited.
3. **Editorial / Reviewed Marketing Data (Separated):** Feature scope (`docs/website/product-feature-registry.md`), Compatibility matrix (`website/src/lib/compatibility.ts`), Verified benchmarks (`docs/audits/...`), and HiDPI screenshots (`docs/screenshots/` synced via `scripts/sync-assets.mjs`) are updated deliberately on release review — never auto-invented from raw commits or experimental branches.

## 2. Stable-Only Selection Rules (`website/release/github.ts`)
- Strictly rejects `draft === true`, `prerelease === true`, non-semver tags (`^v?\d+\.\d+\.\d+$`), and release names matching `experimental|nightly|pre-release|rc|alpha|beta`.
- Strictly rejects asset filenames containing `debug|internal|bench|experimental|nightly|rc|alpha|beta|symbols|test|dev|preview|canary`.
- Cross-checks SHA-256 digests across GitHub digest, `SHA256SUMS.txt`, and `artifact-manifest.json`; any mismatch flags `checksumConflict: true` and hides the hash fail-closed.
- Zero secret tokens embedded in client bundles (`GITHUB_TOKEN` is server-only in Cloudflare Worker / CI build env).

## 3. Caching, Rate Limit & Resilience Contract
- **TTL:** 10 minutes (`TTL = 600_000 ms`), **Retention:** 24 hours (`RETENTION = 86_400_000 ms`), **Error Backoff:** 60 seconds or `Retry-After` / `X-RateLimit-Reset`.
- **In-Isolate Fallback:** Memory cache backs Cloudflare `caches.default` on `*.workers.dev`.
- **Client Bootstrap:** `LandingPage.astro` seeds `#idock-release-snapshot` with `fallbackRelease` (`status: 'cached'`) for instant zero-flash rendering and zero-JS/offline resilience; Cloudflare Worker `worker.ts` rewrites it with fresh edge state (`data-source="worker"`). On static hosts, `release-client.ts` triggers a background `sync()` to refresh if live API is reachable.
- **Graceful Degradation:** If API is unavailable or an asset is missing, buttons fall back cleanly to the official GitHub Releases page (`https://github.com/phohoccode/iDock/releases`) — never dead links or guessed filenames.

## 4. Bilingual Release Notes Parser (`website/release/notes.ts`)
- Parses bilingual `## English` and `## Tiếng Việt` sections.
- Maps editorial headings including `New Features`, `Performance & UX Improvements`, `Experience Improvements`, `Bug Fixes`, `Performance Improvements`, `Important Changes`, and Vietnamese equivalents (`Tính năng mới`, `Cải thiện hiệu suất & Trải nghiệm`, `Cải thiện trải nghiệm`, `Sửa lỗi`, `Thay đổi quan trọng`).
- Sanitizes markdown (`**bold**`, `*italic*`, inline `` `code` ``, markdown links) to plain text, rejects HTML tags (`<`, `>`), raw URLs, commit hashes, and conventional-commit lines (`feat(...)`, `fix(...)`).
- Flattens parent heading bullets ending with `:` combined with indented sub-bullets cleanly so users never see dangling colons.

## 5. Verification Matrix (`website/tests/release.test.mjs`)
All release sync paths are tested via `npm test`:
- Stable asset mapping, URL origin validation, and SHA-256 conflict fail-closed.
- Bilingual `v0.6.0`-style notes with sub-bullets, inline backticks, and `Performance & UX Improvements` headings.
- Draft / prerelease / RC exclusion and malformed timestamp rejection.
- Cache deduplication, HTTP `304`, updates, deletion (`404`), timeout, network loss, HTTP `429` rate limit backoff, web fallback, and cold-start `fallbackRelease`.
