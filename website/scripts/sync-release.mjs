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
  const { getLatest } = await import(
    'data:text/javascript;base64,' + Buffer.from(bundle.outputFiles[0].text).toString('base64')
  );
  const result = await getLatest(fetch, undefined, Date.now, process.env.GITHUB_TOKEN);
  if (result.kind === 'release' && result.complete) {
    const content =
      "import type { Release } from '../src/lib/release-data';\n\n" +
      '// Auto-updated at build time by scripts/sync-release.mjs.\n' +
      '// Used only as a cold-start fallback if all live GitHub endpoints fail.\n' +
      'export const fallbackRelease: Release | null = ' +
      JSON.stringify(result.release, null, 2) +
      ';\n';
    fs.writeFileSync(targetPath, content, 'utf8');
    console.log(`[sync-release] Updated fallback release snapshot (${result.release.tag})`);
  } else if (result.kind === 'absent') {
    const content =
      "import type { Release } from '../src/lib/release-data';\n\n" +
      'export const fallbackRelease: Release | null = null;\n';
    fs.writeFileSync(targetPath, content, 'utf8');
    console.log('[sync-release] No public release found; cleared fallback snapshot');
  }
} catch (error) {
  console.warn(
    '[sync-release] Live GitHub fetch failed; keeping existing fallback snapshot:',
    error instanceof Error ? error.message : String(error),
  );
}
