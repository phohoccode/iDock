import fs from 'node:fs';
import path from 'node:path';
import sharp from 'sharp';

const publicDir = path.resolve(process.cwd(), 'public');
const faviconPath = path.join(publicDir, 'favicon.svg');

if (!fs.existsSync(faviconPath)) {
  throw new Error(`[generate-pwa-icons] Missing ${faviconPath}`);
}

const faviconSvg = fs.readFileSync(faviconPath);

// Standard transparent-corner PNG icons (192x192 and 512x512)
await sharp(faviconSvg)
  .resize(192, 192)
  .png({ compressionLevel: 9 })
  .toFile(path.join(publicDir, 'pwa-192x192.png'));

await sharp(faviconSvg)
  .resize(512, 512)
  .png({ compressionLevel: 9 })
  .toFile(path.join(publicDir, 'pwa-512x512.png'));

// Maskable 512x512 icon: full-bleed background with safe-zone glyph (~68% center)
const maskableBgSvg = Buffer.from(`
<svg width="512" height="512" viewBox="0 0 512 512" xmlns="http://www.w3.org/2000/svg">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="512" y2="512" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#0A84FF" />
      <stop offset="100%" stop-color="#0052CC" />
    </linearGradient>
  </defs>
  <rect width="512" height="512" fill="url(#bg)" />
  <rect x="164" y="108" width="184" height="296" rx="44" fill="none" stroke="#FFFFFF" stroke-width="24" />
  <line x1="220" y1="156" x2="292" y2="156" stroke="#FFFFFF" stroke-width="20" stroke-linecap="round" />
  <circle cx="256" cy="356" r="15" fill="#30D158" />
</svg>
`);

await sharp(maskableBgSvg)
  .png({ compressionLevel: 9 })
  .toFile(path.join(publicDir, 'pwa-maskable-512x512.png'));

// Apple Touch Icon 180x180: opaque background (iOS fills transparency with black)
await sharp(maskableBgSvg)
  .resize(180, 180)
  .png({ compressionLevel: 9 })
  .toFile(path.join(publicDir, 'apple-touch-icon.png'));

console.log('[generate-pwa-icons] Generated pwa-192x192.png, pwa-512x512.png, pwa-maskable-512x512.png, apple-touch-icon.png');
