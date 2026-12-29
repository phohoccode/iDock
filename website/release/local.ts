import type { Plugin, ViteDevServer, PreviewServer } from 'vite';
import { createReleaseService, releaseResponse } from './cache';
import { fallbackPrerelease, fallbackRelease } from './fallback';

export function localReleaseApi(base: string): Plugin {
  const localOrigin = 'http://localhost';
  const path = base.replace(/\/$/, '') + '/api/release';
  const snapshot = createReleaseService(fetch, Date.now, {
    fallbackRelease,
    fallbackPrerelease,
    includePrerelease: true,
  });
  let cached: Response | undefined;
  const cache = {
    match: async () => cached?.clone(),
    put: async (_key: RequestInfo | URL, response: Response) => { cached = response; },
  };

  // Vite runs these hooks only in the local servers. Workers serves the deployed route.
  function configure(server: ViteDevServer | PreviewServer) {
    server.middlewares.use(async (req, res, next) => {
      const pathname = (req.url ?? '').split('?')[0];
      if (pathname !== path && pathname !== path + '/') return next();
      if (req.method !== 'GET') {
        res.writeHead(405, { Allow: 'GET' }).end();
        return;
      }
      try {
        const response = releaseResponse(await snapshot(cache, localOrigin));
        const body = await response.text();
        res.writeHead(response.status, Object.fromEntries(response.headers)).end(body);
      } catch (error) {
        next(error);
      }
    });
  }

  return { name: 'idock-local-release-api', configureServer: configure, configurePreviewServer: configure };
}
