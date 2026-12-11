import type { APIRoute } from 'astro';
import { getBasePath } from '@/lib/paths';

export const prerender = true;

export const GET: APIRoute = ({ site }) => {
  const origin = (site ? site.toString() : 'https://idock.workers.dev').replace(/\/+$/, '');
  const base = getBasePath();
  const sitemapUrl = `${origin}${base}sitemap-index.xml`;

  const body = `User-agent: *\nAllow: /\n\nSitemap: ${sitemapUrl}\n`;
  return new Response(body, {
    headers: {
      'Content-Type': 'text/plain; charset=utf-8',
    },
  });
};
