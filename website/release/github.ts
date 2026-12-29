import { compareSemver, isNewerPrerelease, repository, type Release, type PackageId, type ReleaseAsset } from '../src/lib/release-data';
import { parseNotes } from './notes';

export { compareSemver, isNewerPrerelease };
export const latestUrl = 'https://api.github.com/repos/' + repository.repoOwner + '/' + repository.repoName + '/releases/latest';
export const releasesListUrl = 'https://api.github.com/repos/' + repository.repoOwner + '/' + repository.repoName + '/releases?per_page=10';
const tagPattern = /^v?(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)$/;
const prereleaseTagPattern = /^v?(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)-(?:alpha|beta|rc|preview)(?:\.[0-9A-Za-z-]+)*$/i;
const hashPattern = /^[a-f\d]{64}$/i;
type RawAsset = { name: string; size: number; url: string; digest: string | null };
type Hashes = Map<string, Set<string>>;

export class GitHubError extends Error {
  constructor(response: Response, now: number) {
    super('GitHub releases HTTP ' + response.status);
    const retry = response.headers.get('retry-after');
    const reset = response.headers.get('x-ratelimit-reset');
    this.retryAt = Math.max(
      retry ? (/^\d+$/.test(retry) ? now + Number(retry) * 1000 : Date.parse(retry) || 0) : 0,
      reset && response.headers.get('x-ratelimit-remaining') === '0' ? Number(reset) * 1000 || 0 : 0,
    );
  }
  retryAt: number;
}

function object(value: unknown): Record<string, unknown> {
  return value && typeof value === 'object' ? value as Record<string, unknown> : {};
}

function githubUrl(value: unknown, suffix: string): value is string {
  if (typeof value !== 'string') return false;
  try {
    const url = new URL(value);
    return url.origin === 'https://github.com' && !url.username && !url.password &&
      !url.search && !url.hash && decodeURIComponent(url.pathname) ===
      '/' + repository.repoOwner + '/' + repository.repoName + suffix;
  } catch {
    return false;
  }
}

function asset(value: unknown, tag: string): RawAsset | undefined {
  const { name, size, state, browser_download_url: url, digest } = object(value);
  if (typeof name !== 'string' || !/^[a-z\d][a-z\d._+ -]{0,179}$/i.test(name) || state !== 'uploaded'
    || typeof size !== 'number' || !Number.isSafeInteger(size) || size < 1
    || !githubUrl(url, '/releases/download/' + tag + '/' + name)) return;
  return { name, size, url, digest: typeof digest === 'string' && /^sha256:[a-f\d]{64}$/i.test(digest)
    ? digest.slice(7).toLowerCase() : null };
}

function packageId(name: string, version: string, manifestRole: unknown, allowPrerelease = false): PackageId | undefined {
  const forbidden = allowPrerelease
    ? /(?:^|[._ -])(?:debug|internal|bench(?:mark)?|experimental|nightly|symbols|test|dev|canary)(?:[._ -]|$)/i
    : /(?:^|[._ -])(?:debug|internal|bench(?:mark)?|experimental|nightly|rc\d*|alpha\d*|beta\d*|symbols|test|dev|preview|canary)(?:[._ -]|$)/i;
  if (forbidden.test(name)) return;
  const lower = name.toLowerCase();
  if (manifestRole === 'installer' && lower.endsWith('.exe')) return 'installer';
  if (manifestRole === 'exe' && lower.endsWith('.exe')) return 'exe';
  if (manifestRole === 'portable' && lower.endsWith('.zip')) return 'portable';
  if (manifestRole === 'arm64' && /\.(exe|msi|zip)$/.test(lower)) return 'arm64';
  if (!/^idock[._ -]/.test(lower) || !/(?:^|[._ -])(?:win|windows)(?:[._ -])/.test(lower)) return;
  const coreVersion = version.split('-')[0];
  const versions = lower.match(/\d+\.\d+\.\d+/g);
  if (versions?.some(found => found !== coreVersion)) return;
  if (/[._ -](?:arm64|aarch64)[._ -]/.test(lower) && /\.(exe|zip|msi)$/.test(lower)) return 'arm64';
  if (!/[._ -](?:x64|amd64|x86_64)[._ -]/.test(lower)) return;
  if (/[._ -](?:setup|installer)[._ -]/.test(lower) && /\.(exe|msi)$/.test(lower)) return 'installer';
  if (/[._ -]portable[._ -]/.test(lower) && lower.endsWith('.zip')) return 'portable';
  const exePattern = allowPrerelease
    ? /^idock[._ -](?:v?\d+\.\d+\.\d+(?:-(?:alpha|beta|rc|preview)(?:\.[0-9a-z-]+)*)?[._ -])?(?:windows|win)[._ -](?:x64|amd64|x86_64)\.exe$/
    : /^idock[._ -](?:v?\d+\.\d+\.\d+[._ -])?(?:windows|win)[._ -](?:x64|amd64|x86_64)\.exe$/;
  if (exePattern.test(lower)) return 'exe';
}

function addHash(hashes: Hashes, name: string, hash: unknown) {
  if (typeof hash !== 'string' || !hashPattern.test(hash)) return;
  const values = hashes.get(name) ?? new Set();
  values.add(hash.toLowerCase());
  hashes.set(name, values);
}

async function limitedText(response: Response, max: number): Promise<string> {
  const reader = response.body?.getReader();
  if (!reader) return '';
  const decoder = new TextDecoder();
  let total = 0;
  let result = '';
  for (;;) {
    const { done, value } = await reader.read();
    if (done) return result + decoder.decode();
    total += value.byteLength;
    if (total > max) {
      await reader.cancel();
      throw new Error('Release metadata exceeds size limit');
    }
    result += decoder.decode(value, { stream: true });
  }
}

const metadataLimit = 256 * 1024;
async function readDocument(doc: RawAsset | undefined, fetcher: typeof fetch, signal: AbortSignal) {
  if (!doc || doc.size > metadataLimit) return '';
  const response = await fetcher(doc.url, { signal, redirect: 'manual' });
  let content = response;
  if ([301, 302, 303, 307, 308].includes(response.status)) {
    const redirect = new URL(response.headers.get('location') ?? '', doc.url);
    if (redirect.protocol !== 'https:' || redirect.username || redirect.password || redirect.port
      || !['release-assets.githubusercontent.com', 'objects.githubusercontent.com', 'github-releases.githubusercontent.com'].includes(redirect.hostname)) {
      throw new Error('Untrusted release asset redirect');
    }
    content = await fetcher(redirect.href, { signal, redirect: 'manual' });
  }
  if (!content.ok) throw new Error('Release asset HTTP ' + content.status);
  return limitedText(content, metadataLimit);
}

async function readOptionalDocument(doc: RawAsset | undefined, fetcher: typeof fetch, signal: AbortSignal) {
  try {
    return await readDocument(doc, fetcher, signal);
  } catch {
    return '';
  }
}

async function loadWebReleaseByTag(
  tag: string,
  fetcher: typeof fetch,
  allowPrerelease: boolean,
): Promise<{ kind: 'release'; release: Release; etag: undefined; complete: boolean }> {
  const baseRepo = 'https://github.com/' + repository.repoOwner + '/' + repository.repoName;
  const version = tag.replace(/^v/, '');
  const coreVersion = version.split('-')[0];
  const dlBase = baseRepo + '/releases/download/' + tag + '/';
  const signal = AbortSignal.timeout(4000);
  const [manifestText, sumsText, notesText] = await Promise.all([
    readDocument({ name: 'artifact-manifest.json', size: 1, url: dlBase + 'artifact-manifest.json', digest: null }, fetcher, signal),
    readOptionalDocument({ name: 'SHA256SUMS.txt', size: 1, url: dlBase + 'SHA256SUMS.txt', digest: null }, fetcher, signal),
    readOptionalDocument({ name: 'RELEASE_NOTES.md', size: 1, url: dlBase + 'RELEASE_NOTES.md', digest: null }, fetcher, signal),
  ]);

  const manifest = object(JSON.parse(manifestText));
  const versionMatches = manifest.version === version || (allowPrerelease && manifest.version === coreVersion);
  if (manifest.schema !== 'idock.release_candidate_manifest.v1' || manifest.tag !== tag
    || !versionMatches || !Array.isArray(manifest.artifacts)) {
    throw new Error('Invalid fallback artifact manifest');
  }

  const hashes: Hashes = new Map();
  if (sumsText) {
    for (const line of sumsText.split(/\r?\n/)) {
      const match = line.match(/^([a-f\d]{64})[ \t]+\*?(.+?)\s*$/i);
      if (match) addHash(hashes, match[2], match[1]);
    }
  }

  const assets: RawAsset[] = [];
  const manifestRows = new Map<string, unknown>();
  for (const row of manifest.artifacts.map(object)) {
    const name = row.name;
    const size = row.bytes;
    const sha = row.sha256;
    if (typeof name !== 'string' || !/^[a-z\d][a-z\d._+ -]{0,179}$/i.test(name)
      || typeof size !== 'number' || !Number.isSafeInteger(size) || size < 1) continue;
    const url = dlBase + name;
    if (!githubUrl(url, '/releases/download/' + tag + '/' + name)) continue;
    addHash(hashes, name, sha);
    if (typeof sha === 'string' && hashPattern.test(sha)) manifestRows.set(name, row.role);
    assets.push({ name, size, url, digest: null });
  }

  const packages: Release['packages'] = {};
  const candidates = new Map<PackageId, RawAsset[]>();
  for (const file of assets) {
    const role = packageId(file.name, version, manifestRows.get(file.name), allowPrerelease);
    if (!role) continue;
    const list = candidates.get(role) ?? [];
    list.push(file);
    candidates.set(role, list);
  }
  for (const [role, files] of candidates) {
    const armInstallers = role === 'arm64'
      ? files.filter(file => /[._ -](?:setup|installer)\.(?:exe|msi)$/i.test(file.name)) : [];
    const preferred = armInstallers.length ? armInstallers : files;
    if (preferred.length !== 1) continue;
    const [file] = preferred;
    const values = hashes.get(file.name) ?? new Set();
    const checksumConflict = values.size > 1;
    packages[role] = {
      name: file.name,
      size: file.size,
      url: file.url,
      checksumConflict,
      sha256: !checksumConflict ? values.values().next().value ?? null : null,
    };
  }

  const docNames = ['artifact-manifest.json', ...(sumsText ? ['SHA256SUMS.txt'] : [])];
  const documents: ReleaseAsset[] = docNames.map(name => ({
    name,
    size: 0,
    url: dlBase + name,
    sha256: null,
    checksumConflict: false,
  }));
  const rawDate = typeof manifest.generated_at_utc === 'string' && Number.isFinite(Date.parse(manifest.generated_at_utc))
    ? manifest.generated_at_utc
    : new Date().toISOString().replace(/\.\d{3}Z$/, 'Z');

  const release: Release = {
    id: Math.max(1, Number(version.replace(/\D/g, '')) || 1),
    tag,
    version,
    url: baseRepo + '/releases/tag/' + tag,
    date: rawDate,
    name: `iDock ${tag}`,
    packages,
    documents,
    notes: notesText ? parseNotes(notesText) : { en: {}, vi: {} },
  };
  return { kind: 'release', release, etag: undefined, complete: true } as const;
}

async function getLatestFromWeb(fetcher: typeof fetch): Promise<
  | { kind: 'absent' }
  | { kind: 'release'; release: Release; etag: undefined; complete: boolean }
> {
  const baseRepo = 'https://github.com/' + repository.repoOwner + '/' + repository.repoName;
  const res = await fetcher(baseRepo + '/releases/latest', {
    headers: { 'User-Agent': 'iDock-website' },
    signal: AbortSignal.timeout(4000),
    redirect: 'manual',
  });
  if (res.status === 404 || res.status === 410) return { kind: 'absent' } as const;
  if (![301, 302, 303, 307, 308].includes(res.status)) {
    throw new Error('GitHub releases web HTTP ' + res.status);
  }
  const location = res.headers.get('location') ?? '';
  let tag = '';
  try {
    const target = new URL(location, baseRepo);
    const prefix = '/' + repository.repoOwner + '/' + repository.repoName + '/releases/tag/';
    if (target.origin !== 'https://github.com' || !target.pathname.startsWith(prefix)) {
      throw new Error('Unexpected release redirect');
    }
    tag = decodeURIComponent(target.pathname.slice(prefix.length));
  } catch (err) {
    throw err instanceof Error ? err : new Error('Invalid release redirect');
  }
  if (!tagPattern.test(tag)) return { kind: 'absent' } as const;
  return loadWebReleaseByTag(tag, fetcher, false);
}

async function getLatestPrereleaseFromWeb(fetcher: typeof fetch): Promise<
  | { kind: 'absent' }
  | { kind: 'release'; release: Release; complete: boolean }
> {
  const baseRepo = 'https://github.com/' + repository.repoOwner + '/' + repository.repoName;
  const res = await fetcher(baseRepo + '/releases.atom', {
    headers: { 'User-Agent': 'iDock-website', Accept: 'application/atom+xml, application/xml, text/xml' },
    signal: AbortSignal.timeout(4000),
    redirect: 'manual',
  });
  if (res.status === 404 || res.status === 410) return { kind: 'absent' } as const;
  if (!res.ok) throw new Error('GitHub releases atom HTTP ' + res.status);

  const xml = await limitedText(res, 512 * 1024);
  const tagPrefix = '/' + repository.repoOwner + '/' + repository.repoName + '/releases/tag/';
  const escapedPrefix = tagPrefix.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
  const linkRegex = new RegExp(`href="(?:https://github\\.com)?${escapedPrefix}([^"/?#]+)"`, 'g');
  const tags = new Set<string>();
  for (const match of xml.matchAll(linkRegex)) {
    const rawTag = decodeURIComponent(match[1]);
    if (prereleaseTagPattern.test(rawTag)) tags.add(rawTag);
  }
  const sorted = [...tags].sort((a, b) => compareSemver(b, a));
  for (const tag of sorted) {
    try {
      const { release, complete } = await loadWebReleaseByTag(tag, fetcher, true);
      return { kind: 'release', release, complete } as const;
    } catch {
      continue;
    }
  }
  return { kind: 'absent' } as const;
}

async function parseApiRelease(
  raw: Record<string, unknown>,
  fetcher: typeof fetch,
  allowPrerelease: boolean,
): Promise<{ release: Release; complete: boolean }> {
  const { id, tag_name: tag, html_url: url, published_at: date } = raw;
  if (typeof id !== 'number' || !Number.isSafeInteger(id) || id < 1
    || typeof tag !== 'string' || !githubUrl(url, '/releases/tag/' + tag) || !Array.isArray(raw.assets)
    || typeof date !== 'string' || !/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/.test(date)
    || !Number.isFinite(Date.parse(date))) throw new Error('Invalid GitHub release');

  const version = tag.replace(/^v/, '');
  const coreVersion = version.split('-')[0];
  const assets = raw.assets.map(value => asset(value, tag)).filter((value): value is RawAsset => Boolean(value));
  const docs = assets.filter(({ name }) => /^(?:SHA256SUMS\.txt|artifact-manifest\.json|release-metadata\.json|RELEASE_NOTES\.md|THIRD-PARTY-NOTICES\.txt|sbom\.cdx\.json|compliance-report\.json)$/i.test(name));
  const signal = AbortSignal.timeout(3000);
  const [sumsDoc, manifestDoc] = await Promise.allSettled([
    readDocument(docs.find(({ name }) => /^SHA256SUMS\.txt$/i.test(name)), fetcher, signal),
    readDocument(docs.find(({ name }) => /^artifact-manifest\.json$/i.test(name)), fetcher, signal),
  ]);
  const complete = sumsDoc.status === 'fulfilled' && manifestDoc.status === 'fulfilled';
  if (!complete) console.warn('Could not load all checksum documents', tag);
  const hashes: Hashes = new Map();
  if (sumsDoc.status === 'fulfilled') {
    for (const line of sumsDoc.value.split(/\r?\n/)) {
      const match = line.match(/^([a-f\d]{64})[ \t]+\*?(.+?)\s*$/i);
      if (match) addHash(hashes, match[2], match[1]);
    }
  }
  const manifestRows = new Map<string, unknown>();
  if (manifestDoc.status === 'fulfilled' && manifestDoc.value) {
    try {
      const manifest = object(JSON.parse(manifestDoc.value));
      const versionMatches = manifest.version === version || (allowPrerelease && manifest.version === coreVersion);
      if (manifest.schema === 'idock.release_candidate_manifest.v1' && manifest.tag === tag &&
        versionMatches && Array.isArray(manifest.artifacts)) {
        const sizes = new Map(assets.map(file => [file.name, file.size]));
        for (const row of manifest.artifacts.map(object)) {
          if (typeof row.name !== 'string' || !sizes.has(row.name) || sizes.get(row.name) !== row.bytes) continue;
          addHash(hashes, row.name, row.sha256);
          if (typeof row.sha256 === 'string' && hashPattern.test(row.sha256)) manifestRows.set(row.name, row.role);
        }
      }
    } catch {
      console.warn('Invalid artifact manifest JSON', tag);
    }
  }

  const packages: Release['packages'] = {};
  const candidates = new Map<PackageId, RawAsset[]>();
  for (const file of assets) {
    const role = packageId(file.name, version, manifestRows.get(file.name), allowPrerelease);
    if (!role) continue;
    const files = candidates.get(role) ?? [];
    files.push(file);
    candidates.set(role, files);
  }
  for (const [role, files] of candidates) {
    const armInstallers = role === 'arm64'
      ? files.filter(file => /[._ -](?:setup|installer)\.(?:exe|msi)$/i.test(file.name)) : [];
    const preferred = armInstallers.length ? armInstallers : files;
    if (preferred.length !== 1) {
      console.warn('Ambiguous package', tag, role);
      continue;
    }
    const [file] = preferred;
    // Insertion order is GitHub digest, then sums, then manifest. Any disagreement is fatal for this file's hash.
    const values = new Set([...(file.digest ? [file.digest] : []), ...(hashes.get(file.name) ?? [])]);
    const checksumConflict = values.size > 1;
    if (checksumConflict) console.error('Release SHA-256 mismatch', tag, file.name);
    packages[role] = { name: file.name, size: file.size, url: file.url, checksumConflict,
      sha256: complete && !checksumConflict ? values.values().next().value ?? null : null };
  }
  const documents: ReleaseAsset[] = docs.map(({ name, size, url, digest }) =>
    ({ name, size, url, sha256: digest, checksumConflict: false }));
  const release: Release = {
    id, tag, version, url, date,
    name: typeof raw.name === 'string' && raw.name.trim() ? raw.name.slice(0, 200) : tag,
    packages, documents, notes: parseNotes(typeof raw.body === 'string' ? raw.body : ''),
  };
  return { release, complete };
}

export async function getLatest(fetcher: typeof fetch, etag?: string, now = Date.now, token?: string) {
  const headers = new Headers({ Accept: 'application/vnd.github+json', 'X-GitHub-Api-Version': '2022-11-28', 'User-Agent': 'iDock-website' });
  if (etag) headers.set('If-None-Match', etag);
  if (token) headers.set('Authorization', 'Bearer ' + token);
  try {
    const response = await fetcher(latestUrl, { headers, signal: AbortSignal.timeout(4000), redirect: 'manual' });
    if (response.status === 304 && etag) return { kind: 'unchanged' } as const;
    if (response.status === 404 || response.status === 410) return { kind: 'absent' } as const;
    if (!response.ok) throw new GitHubError(response, now());

    const raw = object(JSON.parse(await limitedText(response, 1024 * 1024)));
    const tag = raw.tag_name;
    const experimental = typeof raw.name === 'string' && /\b(?:experimental|nightly|pre[- ]?release|release candidate|rc\d*|alpha\d*|beta\d*)\b/i.test(raw.name);
    if (raw.draft === true || raw.prerelease === true || experimental || (typeof tag === 'string' && !tagPattern.test(tag))) {
      return { kind: 'absent' } as const;
    }
    if (raw.draft !== false || raw.prerelease !== false) throw new Error('Invalid GitHub release');

    const { release, complete } = await parseApiRelease(raw, fetcher, false);
    return { kind: 'release', release, etag: complete ? response.headers.get('etag') ?? undefined : undefined, complete } as const;
  } catch (apiError) {
    if (apiError instanceof Error && apiError.message === 'Invalid GitHub release') throw apiError;
    try {
      return await getLatestFromWeb(fetcher);
    } catch {
      throw apiError;
    }
  }
}

export async function getLatestPrerelease(fetcher: typeof fetch, now = Date.now, token?: string) {
  const headers = new Headers({ Accept: 'application/vnd.github+json', 'X-GitHub-Api-Version': '2022-11-28', 'User-Agent': 'iDock-website' });
  if (token) headers.set('Authorization', 'Bearer ' + token);
  try {
    const response = await fetcher(releasesListUrl, { headers, signal: AbortSignal.timeout(4000), redirect: 'manual' });
    if (response.status === 404 || response.status === 410) return { kind: 'absent' } as const;
    if (!response.ok) throw new GitHubError(response, now());

    const parsed: unknown = JSON.parse(await limitedText(response, 1024 * 1024));
    if (!Array.isArray(parsed)) return { kind: 'absent' } as const;

    const candidates = parsed
      .map(object)
      .filter(item =>
        item.draft === false &&
        item.prerelease === true &&
        typeof item.tag_name === 'string' &&
        prereleaseTagPattern.test(item.tag_name),
      )
      .sort((a, b) => compareSemver(String(b.tag_name), String(a.tag_name)));

    for (const candidate of candidates) {
      try {
        const { release, complete } = await parseApiRelease(candidate, fetcher, true);
        return { kind: 'release', release, complete } as const;
      } catch {
        continue;
      }
    }
    return { kind: 'absent' } as const;
  } catch (apiError) {
    try {
      return await getLatestPrereleaseFromWeb(fetcher);
    } catch {
      throw apiError;
    }
  }
}
