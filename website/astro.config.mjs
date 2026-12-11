import { defineConfig } from 'astro/config';
import react from '@astrojs/react';
import sitemap from '@astrojs/sitemap';
import tailwindcss from '@tailwindcss/vite';
import { pwaIntegration } from './src/integrations/pwa';
import { localReleaseApi } from './release/local';

const siteUrl =
  process.env.SITE_URL ||
  process.env.CF_PAGES_URL ||
  'https://idock.workers.dev';
const rawBase =
  process.env.BASE_PATH !== undefined ? process.env.BASE_PATH : '/';
const normalizedBase =
  rawBase === '/' || rawBase === ''
    ? '/'
    : `/${rawBase.replace(/^\/+|\/+$/g, '')}`;

export default defineConfig({
  site: siteUrl,
  base: normalizedBase,
  trailingSlash: 'always',
  output: 'static',
  integrations: [
    react(),
    sitemap({
      i18n: {
        defaultLocale: 'en',
        locales: {
          en: 'en-US',
          vi: 'vi-VN',
        },
      },
    }),
    pwaIntegration(),
  ],
  vite: {
    plugins: [tailwindcss(), localReleaseApi(normalizedBase)],
    optimizeDeps: { include: ['lucide-react'] },
    build: {
      cssMinify: true,
    },
  },
  i18n: {
    defaultLocale: 'en',
    locales: ['en', 'vi'],
    routing: {
      prefixDefaultLocale: false,
    },
  },
});
