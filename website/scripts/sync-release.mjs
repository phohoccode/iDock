import fs from 'node:fs';
import path from 'node:path';
import { build } from 'esbuild';

const targetPath = path.resolve(process.cwd(), 'release', 'fallback.ts');

try {
  const bundle = await build({
    entryPoints: ['release/github.ts'],
    bundle: true,
    format: 'esm',
    write: false,
  });
  const { getLatest, getLatestPrerelease, isNewerPrerelease } = await import(
    'data:text/javascript;base64,' + Buffer.from(bundle.outputFiles[0].text).toString('base64')
  );
  const result = await getLatest(fetch, undefined, Date.now, process.env.GITHUB_TOKEN);
  let prerelease = null;
  try {
    const preResult = await getLatestPrerelease(fetch, Date.now, process.env.GITHUB_TOKEN);
    if (preResult.kind === 'release' && preResult.complete) {
      prerelease = preResult.release;
    }
  } catch (preError) {
    console.warn(
      '[sync-release] Live GitHub prerelease fetch failed:',
      preError instanceof Error ? preError.message : String(preError),
    );
  }

  if ((result.kind === 'release' && result.complete) || result.kind === 'absent') {
    const stableRelease = result.kind === 'release' ? result.release : null;
    const activePrerelease = isNewerPrerelease(prerelease, stableRelease) ? prerelease : null;
    const content =
      "import type { Release } from '../src/lib/release-data';\n\n" +
      '// Auto-updated at build time by scripts/sync-release.mjs.\n' +
      '// Used only as a cold-start fallback if all live GitHub endpoints fail.\n' +
      'export const fallbackRelease: Release | null = ' +
      JSON.stringify(stableRelease, null, 2) +
      ';\n\n' +
      'export const fallbackPrerelease: Release | null = ' +
      JSON.stringify(activePrerelease, null, 2) +
      ';\n';
    fs.writeFileSync(targetPath, content, 'utf8');
    console.log(
      `[sync-release] Updated fallback snapshot (stable: ${stableRelease?.tag ?? 'none'}, prerelease: ${activePrerelease?.tag ?? 'none'})`,
    );
  }
} catch (error) {
  console.warn(
    '[sync-release] Live GitHub fetch failed; keeping existing fallback snapshot:',
    error instanceof Error ? error.message : String(error),
  );
}
