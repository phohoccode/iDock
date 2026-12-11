import type { Release } from '../src/lib/release-data';

// Auto-updated at build time by scripts/sync-release.mjs.
// Used only as a cold-start fallback if all live GitHub endpoints fail.
export const fallbackRelease: Release | null = {
  "id": 477832986,
  "tag": "v0.3.0",
  "version": "0.3.0",
  "url": "https://github.com/phohoccode/iDock/releases/tag/v0.3.0",
  "date": "2026-12-11T07:49:59Z",
  "name": "iDock v0.3.0 — Windows x64",
  "packages": {
    "portable": {
      "name": "iDock-v0.3.0-windows-x64-portable.zip",
      "size": 11010639,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.3.0/iDock-v0.3.0-windows-x64-portable.zip",
      "checksumConflict": false,
      "sha256": "d1d07cf13a7558675853324e6ffa0a9c7c63eb1516171e3061322735d7b599f2"
    },
    "installer": {
      "name": "iDock-v0.3.0-windows-x64-setup.exe",
      "size": 9406063,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.3.0/iDock-v0.3.0-windows-x64-setup.exe",
      "checksumConflict": false,
      "sha256": "cc40bccd888545075672d47c0759ba1ea75875b74ad597585a1e00b5d6cedee8"
    },
    "exe": {
      "name": "idock-v0.3.0-windows-x64.exe",
      "size": 23542272,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.3.0/idock-v0.3.0-windows-x64.exe",
      "checksumConflict": false,
      "sha256": "78c5b30305414e534166c93ad25eb52ed50d91cff92c697ddfe687482ab17bc2"
    }
  },
  "documents": [
    {
      "name": "artifact-manifest.json",
      "size": 963,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.3.0/artifact-manifest.json",
      "sha256": "fe2c62f5ac36901c5ede22b722dcf3606a9bacb886278cbf8079e57a5f9113c3",
      "checksumConflict": false
    },
    {
      "name": "compliance-report.json",
      "size": 960,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.3.0/compliance-report.json",
      "sha256": "a697e73ba92bb1200236eb96fd578edd436204b961d69fac34e263fc16efafb4",
      "checksumConflict": false
    },
    {
      "name": "sbom.cdx.json",
      "size": 155069,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.3.0/sbom.cdx.json",
      "sha256": "650bf9a64f63f29ef2b541c290e90969702b10162f1a5dc3fc50c8d5aab30709",
      "checksumConflict": false
    },
    {
      "name": "SHA256SUMS.txt",
      "size": 300,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.3.0/SHA256SUMS.txt",
      "sha256": "3615a1a3ae941daaa06f2602479054c24dfd23b7a0433832bd7b14ef0a6a5615",
      "checksumConflict": false
    }
  ],
  "notes": {
    "en": {},
    "vi": {}
  }
};
