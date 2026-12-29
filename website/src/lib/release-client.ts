import { useSyncExternalStore } from 'react';
import { repository, type ReleaseState } from './release-data';

const loading: ReleaseState = { status: 'loading', release: null };
let current: ReleaseState = loading;
let initialized = false;
const listeners = new Set<() => void>();
let request: Promise<void> | undefined;

function publish(state: ReleaseState) {
  current = state;
  for (const node of document.querySelectorAll('[data-release-tag]')) node.textContent = state.release?.tag ?? '';
  for (const link of document.querySelectorAll<HTMLAnchorElement>('[data-release-link]')) {
    link.href = state.release?.url ?? repository.releasesUrl;
  }
  const seo = document.getElementById('idock-release-seo');
  if (seo) {
    seo.textContent = JSON.stringify({
      '@context': 'https://schema.org',
      '@type': 'SoftwareApplication',
      '@id': seo.dataset.appId,
      softwareVersion: state.release?.version,
      downloadUrl: state.release?.packages.installer?.url ?? state.release?.url ?? repository.releasesUrl,
    });
  }
  listeners.forEach(listener => listener());
}

export function initializeRelease() {
  const bootstrap = document.getElementById('idock-release-snapshot');
  if (!bootstrap || initialized) return;
  initialized = true;

  const sync = () => {
    if (request) return;
    const endpoint = bootstrap.dataset.endpoint;
    if (!endpoint) {
      if (!current.release) publish({ status: 'unavailable', release: null });
      return;
    }
    request = (async () => {
      try {
        const response = await fetch(endpoint, { signal: AbortSignal.timeout(9000), headers: { Accept: 'application/json' } });
        const state = await response.json() as ReleaseState;
        if (!['fresh', 'cached', 'not-found', 'unavailable'].includes(state.status)) throw new Error('Unexpected release response');
        publish(state);
      } catch {
        const preservedPre = current.prerelease ? { prerelease: current.prerelease } : {};
        publish(
          current.release
            ? { status: 'cached', release: current.release, ...preservedPre }
            : { status: 'unavailable', release: null, ...preservedPre },
        );
      } finally {
        request = undefined;
      }
    })();
  };
  if (bootstrap.textContent?.trim()) {
    const initial = JSON.parse(bootstrap.textContent) as ReleaseState;
    publish(initial);
    if (initial.status === 'cached' && bootstrap.dataset.endpoint && bootstrap.dataset.source !== 'worker') {
      sync();
    }
  } else {
    sync();
  }
  window.addEventListener('online', sync);
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => { listeners.delete(listener); };
}

export function useRelease() {
  return useSyncExternalStore(subscribe, () => current, () => loading);
}
