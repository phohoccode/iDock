import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { build } from 'esbuild';

const bundle = await build({
  stdin: {
    contents: "export * from './release/cache'; export * from './release/github'; export * from './src/lib/release-data';",
    resolveDir: fileURLToPath(new URL('..', import.meta.url)),
  },
  bundle: true, format: 'esm', write: false,
});
const {
  createReleaseService,
  getLatest,
  getLatestPrerelease,
  compareSemver,
  isNewerPrerelease,
  TTL,
  RETENTION,
  checksumCommand,
} = await import('data:text/javascript;base64,' + Buffer.from(bundle.outputFiles[0].text).toString('base64'));

const repo = 'https://github.com/phohoccode/iDock';
const hash = 'a'.repeat(64);
const otherHash = 'b'.repeat(64);
const notes = '## English\n### New features\n- **Use your phone** from the computer.\n- feat(cli): internal_name\n- <script>alert(1)</script>\n- fix this 76b7b48\n## Tiếng Việt\n### Sửa lỗi\n- Kết nối ổn định hơn.';

function release(tag = 'v8.0.0') {
  const asset = (name, digest = null) => ({
    name, digest, size: 12345, state: 'uploaded',
    browser_download_url: repo + '/releases/download/' + tag + '/' + encodeURIComponent(name),
  });
  return {
    id: 12, tag_name: tag, draft: false, prerelease: false, published_at: '2025-02-03T04:05:06Z',
    html_url: repo + '/releases/tag/' + tag, body: notes, asset,
    assets: [asset('iDock-win-amd64-installer.exe', 'sha256:' + hash), asset('iDock-portable-windows-x64.zip'),
      asset('iDock-win-arm64-setup.exe'), asset('iDock-windows-x64-debug-setup.exe')],
  };
}

test('selects renamed packages, parses bilingual notes, validates URLs and reports per-file checksum conflicts', async () => {
  const data = release();
  const [installer, portable, arm] = data.assets;
  data.assets.push(data.asset('SHA256SUMS.txt'), data.asset('artifact-manifest.json'),
    { ...data.asset('iDock-windows-x64.exe'), browser_download_url: 'https://example.com/wrong.exe' });
  const result = await getLatest(async url => {
    if (url.endsWith('/latest')) return Response.json(data);
    if (url.endsWith('SHA256SUMS.txt')) return new Response(otherHash + ' *' + installer.name + '\n' + hash + '  ' + portable.name);
    return Response.json({
      schema: 'idock.release_candidate_manifest.v1', tag: data.tag_name, version: '8.0.0',
      artifacts: [installer, portable, arm].map(file => ({ name: file.name, bytes: file.size, sha256: hash })),
    });
  });
  assert.equal(result.kind, 'release');
  const { packages, notes, documents } = result.release;
  assert.equal(packages.installer.checksumConflict, true);
  assert.equal(packages.installer.sha256, null);
  assert.equal(packages.portable.sha256, hash);
  assert.equal(packages.portable.url, portable.browser_download_url);
  assert.equal(packages.arm64.sha256, hash);
  assert.equal(packages.exe, undefined);
  assert.equal(documents.length, 2);
  assert.deepEqual(notes, { en: { features: ['Use your phone from the computer.'] }, vi: { fixes: ['Kết nối ổn định hơn.'] } });
  assert.equal(checksumCommand("file 'a'.zip"), "Get-FileHash -LiteralPath '.\\file ''a''.zip' -Algorithm SHA256");
});

test('handles missing sums, missing packages, empty notes and unsupported releases', async () => {
  const data = release();
  data.body = '';
  data.assets = data.assets.slice(0, 2);
  const found = await getLatest(async () => Response.json(data));
  assert.equal(found.release.packages.installer.sha256, hash);
  assert.equal(found.release.packages.portable.sha256, null);
  assert.equal(found.release.packages.arm64, undefined);
  assert.deepEqual(found.release.notes, { en: {}, vi: {} });
  for (const change of [{ draft: true }, { prerelease: true }, { tag_name: 'v9.0.0-rc.1' }]) {
    assert.equal((await getLatest(async () => Response.json({ ...data, ...change }))).kind, 'absent');
  }
  await assert.rejects(() => getLatest(async () => Response.json({ ...data, published_at: 'unknown' })), /Invalid GitHub release/);
});

test('cache deduplicates refresh, renews 304, applies edits and new releases, and clears deleted releases', async () => {
  const { cache, origin, read, advance } = harness();
  let requests = 0;
  let mode = 'ok';
  let data = release();
  const check = createReleaseService(async (_, options) => {
    requests++;
    await new Promise(resolve => setTimeout(resolve, 5));
    if (mode === '304') {
      assert.equal(options.headers.get('If-None-Match'), '"initial"');
      return new Response(null, { status: 304 });
    }
    if (mode === '404') return new Response(null, { status: 404 });
    return Response.json(data, { headers: { ETag: '"initial"' } });
  }, read);
  const get = () => check(cache, origin);
  assert.ok((await Promise.all(Array.from({ length: 20 }, get))).every(s => s.release.tag === 'v8.0.0'));
  assert.equal(requests, 1);
  advance(TTL);
  mode = '304';
  await get();
  await get();
  assert.equal(requests, 2);
  advance(TTL);
  mode = 'ok';
  data = { ...data, body: '## English\n### Bug fixes\n- The display stays connected.' };
  assert.deepEqual((await get()).release.notes.en, { fixes: ['The display stays connected.'] });
  advance(TTL);
  data = release('v8.1.0');
  assert.equal((await get()).release.tag, 'v8.1.0');
  advance(TTL);
  mode = '404';
  assert.deepEqual(await get(), { status: 'not-found', release: null });
  assert.deepEqual(await get(), { status: 'not-found', release: null });
  assert.equal(requests, 5);
});

test('serves cached data on timeout, rate limit or network loss, with backoff and expiry', async () => {
  const { cache, origin, read, advance } = harness();
  let requests = 0;
  let mode = 'ok';
  const check = createReleaseService(async (url, options) => {
    if (String(url).startsWith('https://api.github.com/')) requests++;
    assert.ok(options.signal instanceof AbortSignal);
    if (mode === 'timeout') throw new DOMException('Timed out', 'TimeoutError');
    if (mode === 'network') throw new TypeError('Network error');
    if (mode === 'rate') return new Response(null, { status: 429, headers: { 'Retry-After': '120' } });
    return Response.json(release());
  }, read);
  const get = () => check(cache, origin);
  mode = 'network';
  assert.equal((await get()).status, 'unavailable');
  advance(TTL);
  mode = 'ok';
  assert.equal((await get()).status, 'fresh');
  advance(TTL);
  mode = 'timeout';
  assert.equal((await get()).status, 'cached');
  advance(60_000);
  mode = 'rate';
  assert.equal((await get()).status, 'cached');
  advance(60_000);
  assert.equal((await get()).status, 'cached');
  assert.equal(requests, 4);
  advance(RETENTION);
  assert.equal((await get()).status, 'unavailable');
});

test('falls back to github.com web endpoints when api.github.com is rate-limited', async () => {
  const result = await getLatest(async (url) => {
    if (url.startsWith('https://api.github.com/')) {
      return new Response('rate limit exceeded', { status: 403 });
    }
    if (url === repo + '/releases/latest') {
      return new Response(null, { status: 302, headers: { Location: repo + '/releases/tag/v0.3.0' } });
    }
    if (url.endsWith('/artifact-manifest.json')) {
      return Response.json({
        schema: 'idock.release_candidate_manifest.v1',
        tag: 'v0.3.0',
        version: '0.3.0',
        generated_at_utc: '2026-12-11T07:42:39Z',
        artifacts: [
          { name: 'iDock-v0.3.0-windows-x64-setup.exe', bytes: 9406063, sha256: hash },
          { name: 'iDock-v0.3.0-windows-x64-portable.zip', bytes: 11010639, sha256: hash },
        ],
      });
    }
    if (url.endsWith('/SHA256SUMS.txt')) {
      return new Response(hash + '  iDock-v0.3.0-windows-x64-setup.exe\n');
    }
    return new Response(null, { status: 404 });
  });
  assert.equal(result.kind, 'release');
  assert.equal(result.release.tag, 'v0.3.0');
  assert.equal(result.release.packages.installer.sha256, hash);
  assert.equal(result.release.packages.portable.sha256, hash);
});

test('uses in-isolate memory cache on workers.dev when caches.default is a no-op and serves fallbackRelease on cold failure', async () => {
  const noopCache = { match: async () => undefined, put: async () => {} };
  const fallback = {
    id: 1, tag: 'v0.3.0', version: '0.3.0', name: 'v0.3.0', date: '2026-12-11T07:49:59Z',
    url: repo + '/releases/tag/v0.3.0', packages: {}, documents: [], notes: { en: {}, vi: {} },
  };
  let apiCalls = 0;
  let webCalls = 0;
  let shouldFail = true;
  const clock = { now: 1_000_000 };
  const check = createReleaseService(
    async (url) => {
      if (String(url).startsWith('https://api.github.com/')) apiCalls++;
      else webCalls++;
      if (shouldFail) throw new TypeError('Network error');
      return Response.json(release('v0.4.0'));
    },
    () => clock.now,
    { fallbackRelease: fallback },
  );

  // Cold-start failure tries API + web fallback, then returns fallbackRelease as cached
  const first = await check(noopCache, 'https://idock.workers.dev');
  assert.equal(first.status, 'cached');
  assert.equal(first.release.tag, 'v0.3.0');
  assert.equal(apiCalls, 1);
  assert.equal(webCalls, 1);

  // Within retry window, in-isolate memory prevents hammering GitHub
  const second = await check(noopCache, 'https://idock.workers.dev');
  assert.equal(second.status, 'cached');
  assert.equal(apiCalls, 1);
  assert.equal(webCalls, 1);

  // After retry window, recovers to live v0.4.0 and caches it in memory even with noopCache
  clock.now += 61_000;
  shouldFail = false;
  const third = await check(noopCache, 'https://idock.workers.dev');
  assert.equal(third.status, 'fresh');
  assert.equal(third.release.tag, 'v0.4.0');
  assert.equal(apiCalls, 2);

  const fourth = await check(noopCache, 'https://idock.workers.dev');
  assert.equal(fourth.status, 'fresh');
  assert.equal(fourth.release.tag, 'v0.4.0');
  assert.equal(apiCalls, 2);
});

test('parses v0.6.0-style bilingual notes with Performance & UX headings, inline backticks, and nested sub-bullets without dangling colons', async () => {
  const data = release('v0.6.0');
  data.body = [
    '## English',
    '### New Features',
    '- **Adaptive Streaming**: Smooth tuning.',
    '- **Native File & Media Bridge (USB & Wi-Fi)**:',
    '  - Export original photos from `/DCIM` with `Auto · USB · Wi-Fi` switcher.',
    '  - Drop files into `iDock` folder.',
    '### Performance & UX Improvements',
    '- **Control Hub Polish**: Unified `540 × 700` layout.',
    '## Tiếng Việt',
    '### Tính năng mới',
    '- **Truyền Ảnh & Tệp hai chiều**:',
    '  - Xuất ảnh gốc và kéo thả vào `Thư mục iDock`.',
    '### Cải thiện hiệu suất & Trải nghiệm',
    '- **Làm mới Control Hub**: Giao diện `540 × 700` mượt mà.',
  ].join('\n');
  const result = await getLatest(async () => Response.json(data));
  assert.equal(result.kind, 'release');
  assert.deepEqual(result.release.notes.en.features, [
    'Adaptive Streaming: Smooth tuning.',
    'Native File & Media Bridge (USB & Wi-Fi): Export original photos from /DCIM with Auto · USB · Wi-Fi switcher.',
    'Native File & Media Bridge (USB & Wi-Fi): Drop files into iDock folder.',
  ]);
  assert.deepEqual(result.release.notes.en.performance, [
    'Control Hub Polish: Unified 540 × 700 layout.',
  ]);
  assert.deepEqual(result.release.notes.vi.features, [
    'Truyền Ảnh & Tệp hai chiều: Xuất ảnh gốc và kéo thả vào Thư mục iDock.',
  ]);
  assert.deepEqual(result.release.notes.vi.performance, [
    'Làm mới Control Hub: Giao diện 540 × 700 mượt mà.',
  ]);
});

test('getLatestPrerelease parses beta packages, picks highest semver, and auto-hides once stable supersedes it', async () => {
  const beta1 = release('v0.8.0-beta.1');
  beta1.prerelease = true;
  beta1.assets = [
    beta1.asset('iDock-v0.8.0-beta.1-windows-x64-setup.exe', 'sha256:' + hash),
    beta1.asset('iDock-v0.8.0-beta.1-windows-x64-portable.zip'),
    beta1.asset('idock-v0.8.0-beta.1-windows-x64.exe'),
    beta1.asset('iDock-v0.8.0-beta.1-windows-x64-debug-setup.exe'),
  ];
  const beta2 = release('v0.8.0-beta.2');
  beta2.prerelease = true;
  beta2.assets = [
    beta2.asset('iDock-v0.8.0-beta.2-windows-x64-setup.exe', 'sha256:' + hash),
    beta2.asset('iDock-v0.8.0-beta.2-windows-x64-portable.zip'),
    beta2.asset('idock-v0.8.0-beta.2-windows-x64.exe'),
  ];
  const draftBeta = { ...release('v0.9.0-beta.1'), prerelease: true, draft: true };
  const stableOld = release('v0.7.1');

  const preResult = await getLatestPrerelease(async () => Response.json([draftBeta, beta1, stableOld, beta2]));
  assert.equal(preResult.kind, 'release');
  assert.equal(preResult.release.tag, 'v0.8.0-beta.2');
  assert.equal(preResult.release.packages.installer.name, 'iDock-v0.8.0-beta.2-windows-x64-setup.exe');
  assert.equal(preResult.release.packages.portable.name, 'iDock-v0.8.0-beta.2-windows-x64-portable.zip');
  assert.equal(preResult.release.packages.exe.name, 'idock-v0.8.0-beta.2-windows-x64.exe');

  assert.equal(compareSemver('0.8.0-beta.1', '0.7.1'), 1);
  assert.equal(compareSemver('0.8.0-beta.2', '0.8.0-beta.1'), 1);
  assert.equal(compareSemver('0.8.0-beta.1', '0.8.0'), -1);
  assert.equal(isNewerPrerelease(preResult.release, { ...preResult.release, version: '0.7.1' }), true);
  assert.equal(isNewerPrerelease(preResult.release, { ...preResult.release, version: '0.8.0' }), false);

  const { cache, origin, read, advance } = harness();
  let stableTag = 'v0.7.1';
  const service = createReleaseService(
    async url => {
      if (String(url).includes('/releases?')) return Response.json([beta1, release(stableTag)]);
      return Response.json(release(stableTag));
    },
    read,
    { includePrerelease: true },
  );
  const withBeta = await service(cache, origin);
  assert.equal(withBeta.release.tag, 'v0.7.1');
  assert.equal(withBeta.prerelease.tag, 'v0.8.0-beta.1');

  advance(TTL);
  stableTag = 'v0.8.0';
  const afterStable = await service(cache, origin);
  assert.equal(afterStable.release.tag, 'v0.8.0');
  assert.equal('prerelease' in afterStable, false);
});

test('getLatestPrerelease falls back to github.com releases.atom when api.github.com is rate-limited, and cache keeps fallbackPrerelease on prerelease failure', async () => {
  const atomResult = await getLatestPrerelease(async url => {
    if (String(url).startsWith('https://api.github.com/')) {
      return new Response('rate limit exceeded', { status: 403 });
    }
    if (url === repo + '/releases.atom') {
      return new Response(
        `<feed><entry><link rel="alternate" href="${repo}/releases/tag/v0.8.0-beta.1"/></entry><entry><link rel="alternate" href="${repo}/releases/tag/v0.7.1"/></entry></feed>`,
        { headers: { 'Content-Type': 'application/atom+xml' } },
      );
    }
    if (String(url).endsWith('/v0.8.0-beta.1/artifact-manifest.json')) {
      return Response.json({
        schema: 'idock.release_candidate_manifest.v1',
        tag: 'v0.8.0-beta.1',
        version: '0.8.0-beta.1',
        generated_at_utc: '2026-12-29T15:04:22Z',
        artifacts: [
          { name: 'iDock-v0.8.0-beta.1-windows-x64-setup.exe', bytes: 18996113, sha256: hash },
          { name: 'iDock-v0.8.0-beta.1-windows-x64-portable.zip', bytes: 26223150, sha256: hash },
        ],
      });
    }
    if (String(url).endsWith('/SHA256SUMS.txt')) {
      return new Response(hash + '  iDock-v0.8.0-beta.1-windows-x64-setup.exe\n');
    }
    return new Response(null, { status: 404 });
  });
  assert.equal(atomResult.kind, 'release');
  assert.equal(atomResult.release.tag, 'v0.8.0-beta.1');
  assert.equal(atomResult.release.packages.installer.sha256, hash);

  const { cache, origin, read } = harness();
  const fallbackPre = atomResult.release;
  const service = createReleaseService(
    async url => {
      if (String(url).includes('/releases?') || String(url).endsWith('/releases.atom')) {
        return new Response('rate limit exceeded', { status: 403 });
      }
      return Response.json(release('v0.7.1'));
    },
    read,
    { includePrerelease: true, fallbackPrerelease: fallbackPre },
  );
  const state = await service(cache, origin);
  assert.equal(state.status, 'fresh');
  assert.equal(state.release.tag, 'v0.7.1');
  assert.equal(state.prerelease.tag, 'v0.8.0-beta.1');
});

function harness() {
  let stored;
  let clock = Date.now();
  return {
    origin: 'https://fixture.test',
    cache: { match: async () => stored?.clone(), put: async (_, value) => { stored = value.clone(); } },
    read: () => clock,
    advance(ms) { clock += ms; },
  };
}
