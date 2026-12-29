import { GitHubError, getLatest, getLatestPrerelease } from './github';
import { isNewerPrerelease, type Release, type ReleaseState } from '../src/lib/release-data';

export const TTL = 10 * 60 * 1000;
export const RETENTION = 24 * 60 * 60 * 1000;
const RETRY = 60 * 1000;
const cachePath = '/__idock_release_snapshot_v4';

type Entry = {
  release: Release | null;
  prerelease?: Release | null;
  kind: 'release' | 'absent' | 'error';
  checked: number;
  retryAt: number;
  etag?: string;
};

type ReleaseCache = Pick<Cache, 'match' | 'put'>;

export function releaseResponse(state: ReleaseState): Response {
  const status = state.status === 'not-found' ? 404 : state.status === 'unavailable' ? 503 : 200;
  return Response.json(state, {
    status,
    headers: {
      'Cache-Control': state.status === 'fresh' ? 'public, max-age=30' : 'no-store',
      'Access-Control-Allow-Origin': '*',
      'X-Content-Type-Options': 'nosniff',
    },
  });
}

export interface ReleaseServiceOptions {
  fallbackRelease?: Release | null;
  fallbackPrerelease?: Release | null;
  includePrerelease?: boolean;
  getToken?: () => string | undefined;
}

export function createReleaseService(
  fetcher: typeof fetch = fetch,
  now = Date.now,
  options: ReleaseServiceOptions = {},
) {
  const pending = new Map<string, Promise<Entry>>();
  // Cloudflare Cache API (caches.default) is a no-op on *.workers.dev subdomains, so keep
  // an in-isolate memory copy to deduplicate requests and retain snapshots across warm requests.
  const memory = new Map<string, Entry>();

  async function refresh(cache: ReleaseCache, key: string, previous?: Entry): Promise<Entry> {
    let entry: Entry;
    const token = options.getToken?.();
    let prerelease: Release | null | undefined = previous?.prerelease;
    if (options.includePrerelease) {
      try {
        const pre = await getLatestPrerelease(fetcher, now, token);
        prerelease = pre.kind === 'release' ? pre.release : null;
      } catch (error) {
        console.warn('iDock prerelease refresh failed', error instanceof Error ? error.message : String(error));
      }
    }
    try {
      const result = await getLatest(fetcher, previous?.etag, now, token);
      const checked = now();
      if (result.kind === 'unchanged' && previous?.kind === 'release') {
        entry = { ...previous, ...(options.includePrerelease ? { prerelease } : {}), checked, retryAt: checked + TTL };
      } else if (result.kind === 'release') {
        entry = { kind: 'release', release: result.release, ...(options.includePrerelease ? { prerelease } : {}), etag: result.etag, checked,
          retryAt: checked + (result.complete ? TTL : RETRY) };
      } else {
        entry = { kind: 'absent', release: null, ...(options.includePrerelease ? { prerelease } : {}), checked, retryAt: checked + TTL };
      }
    } catch (error) {
      console.warn('iDock release refresh failed', error instanceof Error ? error.message : String(error));
      entry = {
        release: previous?.release ?? null,
        ...(options.includePrerelease ? { prerelease } : {}),
        etag: previous?.etag,
        checked: previous?.checked ?? now(), kind: 'error',
        retryAt: Math.max(now() + RETRY, error instanceof GitHubError ? error.retryAt : 0),
      };
    }
    memory.set(key, entry);
    try {
      await cache.put(key, Response.json(entry, {
        headers: { 'Cache-Control': 'public, max-age=' + Math.ceil(RETENTION / 1000) },
      }));
    } catch {
      console.warn('Could not store iDock release snapshot');
    }
    return entry;
  }

  return async (cache: ReleaseCache, origin: string, keepAlive?: (promise: Promise<unknown>) => void): Promise<ReleaseState> => {
    const key = origin + cachePath;
    let entry: Entry | undefined;
    try {
      const stored = await cache.match(key);
      if (stored) entry = await stored.json() as Entry;
    } catch {
      console.warn('Could not read iDock release snapshot');
    }
    if (!entry) entry = memory.get(key);
    if (entry && now() - entry.checked >= RETENTION) {
      entry = undefined;
      memory.delete(key);
    }

    if (!entry || entry.retryAt <= now()) {
      let refreshPromise = pending.get(key);
      if (!refreshPromise) {
        refreshPromise = refresh(cache, key, entry).finally(() => pending.delete(key));
        pending.set(key, refreshPromise);
        keepAlive?.(refreshPromise);
      }
      entry = await refreshPromise;
    }
    const withPrerelease = (resolvedRelease: Release | null) => {
      if (!options.includePrerelease) return {};
      const candidate = entry.prerelease !== undefined
        ? entry.prerelease
        : (options.fallbackPrerelease ?? null);
      return isNewerPrerelease(candidate, resolvedRelease) ? { prerelease: candidate } : {};
    };
    if (entry.release) {
      return { release: entry.release, status: entry.kind === 'error' ? 'cached' : 'fresh', ...withPrerelease(entry.release) };
    }
    if (entry.kind === 'error' && options.fallbackRelease) {
      return { release: options.fallbackRelease, status: 'cached', ...withPrerelease(options.fallbackRelease) };
    }
    return { release: null, status: entry.kind === 'absent' ? 'not-found' : 'unavailable', ...withPrerelease(null) };
  };
}
