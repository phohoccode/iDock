import fs from 'node:fs';
import path from 'node:path';
import sharp from 'sharp';

const sourceDir = path.resolve(process.cwd(), '..', 'docs', 'screenshots');
const targetDir = path.resolve(process.cwd(), 'public', 'screenshots');

async function syncScreenshots(sourceDir, targetDir) {
  fs.mkdirSync(targetDir, { recursive: true });
  for (const file of fs.readdirSync(sourceDir)) {
    if (!file.toLowerCase().endsWith('.png')) continue;
    const src = path.join(sourceDir, file);
    const dstPng = path.join(targetDir, file);
    fs.copyFileSync(src, dstPng);

    const name = file.replace(/\.png$/i, '');
    await Promise.all([
      sharp(src).resize({ width: 720, withoutEnlargement: true })
        .webp({ quality: 84, effort: 5 }).toFile(path.join(targetDir, `${name}.webp`)),
      sharp(src).resize({ width: 360, withoutEnlargement: true })
        .webp({ quality: 84, effort: 5 }).toFile(path.join(targetDir, `${name}-360.webp`)),
    ]);
  }
}

if (fs.existsSync(sourceDir)) {
  await syncScreenshots(sourceDir, targetDir);
  await syncScreenshots(path.join(sourceDir, 'en'), path.join(targetDir, 'en'));
  console.log('[sync-assets] Synchronized PNG + optimized HiDPI WebP screenshots');
} else {
  console.warn('[sync-assets] Source docs/screenshots/ not found; using existing public/screenshots/');
}
