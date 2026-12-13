import type { Release } from '../src/lib/release-data';

// Auto-updated at build time by scripts/sync-release.mjs.
// Used only as a cold-start fallback if all live GitHub endpoints fail.
export const fallbackRelease: Release | null = {
  "id": 480206201,
  "tag": "v0.5.0",
  "version": "0.5.0",
  "url": "https://github.com/phohoccode/iDock/releases/tag/v0.5.0",
  "date": "2026-12-13T08:07:49Z",
  "name": "iDock v0.5.0 — Windows x64",
  "packages": {
    "portable": {
      "name": "iDock-v0.5.0-windows-x64-portable.zip",
      "size": 11238939,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.5.0/iDock-v0.5.0-windows-x64-portable.zip",
      "checksumConflict": false,
      "sha256": "469d0ec498b3604e6f7fcc2e3f1e1b74fa270b256b0007d55f63aa481f0b4dc4"
    },
    "installer": {
      "name": "iDock-v0.5.0-windows-x64-setup.exe",
      "size": 9546187,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.5.0/iDock-v0.5.0-windows-x64-setup.exe",
      "checksumConflict": false,
      "sha256": "b533e552f06eecf79e850af5fba7753ba89adf628ae27ba42fb29c23336f45ba"
    },
    "exe": {
      "name": "idock-v0.5.0-windows-x64.exe",
      "size": 24051200,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.5.0/idock-v0.5.0-windows-x64.exe",
      "checksumConflict": false,
      "sha256": "62f8c10b6bc10fafa58f7237ec7c93e81c0b288b33d57d49ae37bba3eea4bbb5"
    }
  },
  "documents": [
    {
      "name": "artifact-manifest.json",
      "size": 1040,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.5.0/artifact-manifest.json",
      "sha256": "84e36357dbaf1159310d47b2c37d35c253e139b71928dd1a93cacd34d1788213",
      "checksumConflict": false
    },
    {
      "name": "compliance-report.json",
      "size": 612,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.5.0/compliance-report.json",
      "sha256": "e3ed18734cfc08114cd71769ca351056a8221018a08a470a10713b93a79752db",
      "checksumConflict": false
    },
    {
      "name": "sbom.cdx.json",
      "size": 154700,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.5.0/sbom.cdx.json",
      "sha256": "c759a6b75c6ddd7eb8a50672978905886889ba5f4489b10d1f655ef0e2d53496",
      "checksumConflict": false
    },
    {
      "name": "SHA256SUMS.txt",
      "size": 300,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.5.0/SHA256SUMS.txt",
      "sha256": "1c1b2890245941159f68d142d1ec6bcd0d71d88c1a731e8a41baed3c7a1cc44d",
      "checksumConflict": false
    }
  ],
  "notes": {
    "en": {},
    "vi": {}
  }
};
