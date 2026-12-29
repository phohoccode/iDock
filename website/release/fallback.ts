import type { Release } from '../src/lib/release-data';

// Auto-updated at build time by scripts/sync-release.mjs.
// Used only as a cold-start fallback if all live GitHub endpoints fail.
export const fallbackRelease: Release | null = {
  "id": 500342252,
  "tag": "v0.7.1",
  "version": "0.7.1",
  "url": "https://github.com/phohoccode/iDock/releases/tag/v0.7.1",
  "date": "2026-12-28T04:17:39Z",
  "name": "iDock v0.7.1 — Windows x64",
  "packages": {
    "portable": {
      "name": "iDock-v0.7.1-windows-x64-portable.zip",
      "size": 11919560,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.7.1/iDock-v0.7.1-windows-x64-portable.zip",
      "checksumConflict": false,
      "sha256": "5eb002e20ce601120ddf3ac9eccd19005feaa0da645187638d36d20d6bbfacf5"
    },
    "installer": {
      "name": "iDock-v0.7.1-windows-x64-setup.exe",
      "size": 9973362,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.7.1/iDock-v0.7.1-windows-x64-setup.exe",
      "checksumConflict": false,
      "sha256": "06a9db22549d943c8ae96b0e6d4c0f8edb5979bcf04cee823e609bcb128f1887"
    },
    "exe": {
      "name": "idock-v0.7.1-windows-x64.exe",
      "size": 25601536,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.7.1/idock-v0.7.1-windows-x64.exe",
      "checksumConflict": false,
      "sha256": "e332c877f2b7ca381a4839473d29f3b9f42e32a5c2433ad97903e69af15bd0a1"
    }
  },
  "documents": [
    {
      "name": "artifact-manifest.json",
      "size": 1040,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.7.1/artifact-manifest.json",
      "sha256": "a9c548f1bfaee6ba7e50bfe50953ef74fc33ff0f007f592eb9b9cba8d176358a",
      "checksumConflict": false
    },
    {
      "name": "compliance-report.json",
      "size": 612,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.7.1/compliance-report.json",
      "sha256": "c9daabd7fb49e56e9ac0bed0e7eb7a1f112270fce68a142261a1c36042e6fcc8",
      "checksumConflict": false
    },
    {
      "name": "sbom.cdx.json",
      "size": 154368,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.7.1/sbom.cdx.json",
      "sha256": "c8cb9d41a9a9f5adcffd27e1b86de9bc3048ad684a880adae8e3f0f492dee435",
      "checksumConflict": false
    },
    {
      "name": "SHA256SUMS.txt",
      "size": 300,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.7.1/SHA256SUMS.txt",
      "sha256": "fe5c9498aa4a1aefad3e41535af03c4f6c30ddc7db43ddb38be38d27750dbe6e",
      "checksumConflict": false
    }
  ],
  "notes": {
    "en": {},
    "vi": {
      "fixes": [
        "Nhận diện thao tác viền màn hình chuẩn hơn trên mọi kích thước & hướng xoay: Chuyển vùng mép màn hình sang giới hạn theo point thực tế trên iPhone SE / Pro / Pro Max (cả Dọc và Ngang), rút ngắn thời gian giữ mép (75 ms) và tránh chạm nhầm vào thanh tab dưới cùng."
      ]
    }
  }
};

export const fallbackPrerelease: Release | null = {
  "id": 502561682,
  "tag": "v0.8.0-beta.1",
  "version": "0.8.0-beta.1",
  "url": "https://github.com/phohoccode/iDock/releases/tag/v0.8.0-beta.1",
  "date": "2026-12-29T15:04:22Z",
  "name": "iDock v0.8.0-beta.1 — Windows x64",
  "packages": {
    "portable": {
      "name": "iDock-v0.8.0-beta.1-windows-x64-portable.zip",
      "size": 26223150,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.8.0-beta.1/iDock-v0.8.0-beta.1-windows-x64-portable.zip",
      "checksumConflict": false,
      "sha256": "5f23bf32f05e3b16ab6bd3749e5509956a20621db47d3f3cfcbb23c762be77fe"
    },
    "installer": {
      "name": "iDock-v0.8.0-beta.1-windows-x64-setup.exe",
      "size": 18996113,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.8.0-beta.1/iDock-v0.8.0-beta.1-windows-x64-setup.exe",
      "checksumConflict": false,
      "sha256": "b18a1b81f364aa4eb72bc3a346a781fc801d3b25aed81ccce74498a371751c87"
    },
    "exe": {
      "name": "idock-v0.8.0-beta.1-windows-x64.exe",
      "size": 28523520,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.8.0-beta.1/idock-v0.8.0-beta.1-windows-x64.exe",
      "checksumConflict": false,
      "sha256": "c782df4c4bd8d8649c443e64537429a3b576ae93be33b410287c10520cbd7518"
    }
  },
  "documents": [
    {
      "name": "artifact-manifest.json",
      "size": 1076,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.8.0-beta.1/artifact-manifest.json",
      "sha256": "4cd571b6692b1d767f6fe7b7f84a3858cdf92914b319349cc27f4ae066baa929",
      "checksumConflict": false
    },
    {
      "name": "compliance-report.json",
      "size": 612,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.8.0-beta.1/compliance-report.json",
      "sha256": "649f6795134ceb63a20e664c76494e7fcb2cff1f149ea7af935dd0c6b3e3a5a6",
      "checksumConflict": false
    },
    {
      "name": "sbom.cdx.json",
      "size": 191508,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.8.0-beta.1/sbom.cdx.json",
      "sha256": "c0497950f6deabd0af47eb6f353ee9df190c340e6b657dc37239ec7abb86fe12",
      "checksumConflict": false
    },
    {
      "name": "SHA256SUMS.txt",
      "size": 321,
      "url": "https://github.com/phohoccode/iDock/releases/download/v0.8.0-beta.1/SHA256SUMS.txt",
      "sha256": "5eb0636189ea9a8c1935e3add9ac0ec20f2825c69c9d04f454d8434fd0d3f213",
      "checksumConflict": false
    }
  ],
  "notes": {
    "en": {},
    "vi": {}
  }
};
