import { createReleaseService, releaseResponse } from './release/cache';
import { fallbackPrerelease, fallbackRelease } from './release/fallback';
import { repository } from './src/lib/release-data';

type WorkerEnvironment = {
  ASSETS: { fetch: (request: Request) => Promise<Response> };
  GITHUB_TOKEN?: string;
};
type Context = { waitUntil(promise: Promise<unknown>): void };
type HtmlElement = {
  setInnerContent(value: string, options?: { html: boolean }): void;
  setAttribute(name: string, value: string): void;
  getAttribute(name: string): string | null;
};
declare class HTMLRewriter {
  on(selector: string, handler: { element(element: HtmlElement): void }): HTMLRewriter;
  transform(response: Response): Response;
}

let activeToken: string | undefined;
const loadRelease = createReleaseService(fetch, Date.now, {
  fallbackRelease,
  fallbackPrerelease,
  includePrerelease: true,
  getToken: () => activeToken,
});
const toScriptJson = (value: unknown) => JSON.stringify(value).replace(/</g, '\\u003c');

export default {
  async fetch(request: Request, env: WorkerEnvironment, ctx: Context): Promise<Response> {
    activeToken = env.GITHUB_TOKEN;
    const url = new URL(request.url);
    const isApi = url.pathname === '/api/release' || url.pathname === '/api/release/';
    const isLanding = /^\/(?:vi\/?)?$/.test(url.pathname);
    if (!isApi && (!isLanding || request.method !== 'GET')) return env.ASSETS.fetch(request);
    if (isApi && request.method !== 'GET') return new Response(null, { status: 405, headers: { Allow: 'GET' } });

    const cache = (caches as CacheStorage & { default: Cache }).default;
    const snapshot = () => loadRelease(cache, url.origin, promise => ctx.waitUntil(promise));

    if (isApi) return releaseResponse(await snapshot());

    // Static HTML remains cacheable as an asset. The transformed response includes runtime data.
    const assetHeaders = new Headers(request.headers);
    assetHeaders.delete('if-none-match');
    assetHeaders.delete('if-modified-since');
    const html = await env.ASSETS.fetch(new Request(request, { headers: assetHeaders }));
    if (!html.ok || !html.headers.get('content-type')?.includes('text/html')) return html;
    const state = await snapshot();
    const release = state.release;
    const headers = new Headers(html.headers);
    for (const name of ['etag', 'content-length', 'last-modified']) headers.delete(name);
    headers.set('Cache-Control', 'no-cache');
    return new HTMLRewriter()
      .on('#idock-release-snapshot', {
        element: el => {
          el.setAttribute('data-source', 'worker');
          if (!el.getAttribute('data-endpoint')) el.setAttribute('data-endpoint', '/api/release/');
          el.setInnerContent(toScriptJson(state), { html: true });
        },
      })
      .on('[data-release-tag]', { element: el => el.setInnerContent(release?.tag ?? '') })
      .on('[data-release-link]', { element: el => el.setAttribute('href', release?.url ?? repository.releasesUrl) })
      .on('#idock-release-seo', {
        element: el => el.setInnerContent(toScriptJson({
          '@context': 'https://schema.org',
          '@type': 'SoftwareApplication',
          '@id': el.getAttribute('data-app-id'),
          ...(release && { softwareVersion: release.version }),
          downloadUrl: release?.packages.installer?.url ?? release?.url ?? repository.releasesUrl,
        }), { html: true }),
      })
      .transform(new Response(html.body, { status: html.status, headers }));
  },
};
