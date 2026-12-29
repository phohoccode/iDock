import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { build } from 'esbuild';

const bundle = await build({
  stdin: {
    contents: `
      export { getProductShowcase } from './src/lib/product-showcase';
      export { getDictionary } from './src/i18n';
      export { getCompatibility } from './src/lib/compatibility';
      export { HERO_SIM_COPY } from './src/components/hero/useHeroStage';
    `,
    resolveDir: fileURLToPath(new URL('..', import.meta.url)),
  },
  bundle: true, format: 'esm', write: false,
});
const { getProductShowcase, getDictionary, getCompatibility, HERO_SIM_COPY } =
  await import('data:text/javascript;base64,' + Buffer.from(bundle.outputFiles[0].text).toString('base64'));

test('each gallery loads native Control Hub screenshots in the page language', () => {
  const en = getProductShowcase('en').features;
  const vi = getProductShowcase('vi').features;
  assert.deepEqual(en.map(item => item.id), vi.map(item => item.id));
  for (const [i, item] of en.entries()) {
    if (item.id === 'floating') continue;
    const png = image => readFileSync(new URL('../public/screenshots/' + image + '.png', import.meta.url));
    assert.equal(item.image, 'en/' + vi[i].image);
    assert.ok(!png(item.image).equals(png(vi[i].image)), item.id);
    for (const { image } of [item, vi[i]]) {
      for (const ext of ['.webp', '-360.webp']) {
        assert.ok(existsSync(new URL('../public/screenshots/' + image + ext, import.meta.url)), image + ext);
      }
    }
  }
});

test('both languages offer the same demo actions, help and commands', () => {
  const en = getDictionary('en');
  const vi = getDictionary('vi');
  assert.deepEqual(en.features.items.map(item => item.preset), vi.features.items.map(item => item.preset));
  assert.equal(en.faq.items.length, vi.faq.items.length);
  const commands = dict => dict.modes.tabs.cli.commands.map(({ command, output }) => ({
    command,
    tags: output.flatMap(step => step.lines.flatMap(line => line.match(/^\[(?:PASS|OK|WARN|FAIL|INFO)\]/) ?? [])),
  }));
  assert.deepEqual(commands(en), commands(vi));
});

for (const locale of ['vi', 'en']) {
  const dict = getDictionary(locale);
  const setup = getCompatibility(locale);
  const gallery = getProductShowcase(locale);
  const { performance, download } = dict;

  test(locale + ' keeps the main page concise and free of implementation jargon', () => {
    const paragraphs = [
      dict.hero.subtitle, dict.features.subtitle, dict.useCases.subtitle,
      performance.subtitle, dict.modes.subtitle, dict.gettingStarted.subtitle,
      dict.faq.subtitle, download.subtitle, download.detectedOsOther, dict.footer.privacyNote,
      ...dict.features.items.flatMap(item => [item.body, item.scopeNote]),
      ...dict.features.connectivity.methods.flatMap(item => [item.summary, item.requirement]),
      ...dict.useCases.items.map(item => item.benefit),
      ...performance.pillars.map(item => item.description),
      ...gallery.features.map(item => item.description),
      ...setup.requirements.map(item => item.detail),
      ...setup.guides.flatMap(guide => guide.steps.map(step => step.detail)),
      ...download.packages.flatMap(pkg => pkg.bullets),
      download.beta.description,
    ];
    for (const text of paragraphs) assert.ok(text.trim().split(/\s+/).length <= 25, text);

    const main = [
      ...paragraphs, HERO_SIM_COPY[locale], dict.meta, dict.nav, dict.hero, dict.features, dict.useCases,
      performance.title, performance.pillars, dict.modes.title, gallery.features,
      dict.gettingStarted, setup.requirements, setup.guides, dict.faq, download.packages,
      dict.footer, dict.pwa,
    ];
    const jargon = /\b(?:WASAPI|SmoothMailbox|CoreDevice|WDA|DXVA|NV12|P95|HID|Hot[- ]?Swap|Pasteboard|UDP|codec|pipeline|CLI|TUI|GPU|CPU|FPS|HUD|SHA-?256|usbmuxd)\b/i;
    function checkText(value) {
      if (typeof value === 'string') assert.doesNotMatch(value, jargon);
      if (value && typeof value === 'object') {
        for (const [key, child] of Object.entries(value)) {
          if (key !== 'id') checkText(child);
        }
      }
    }
    checkText(main);
  });

  test(locale + ' retains setup names, Android coverage, download choices and advanced details', () => {
    const help = JSON.stringify([setup.requirements, setup.details, dict.faq]);
    for (const name of ['Apple Devices', 'HEVC Video Extensions', 'Media Feature Pack',
      'SmartScreen', 'Telex', 'VNI', 'Android', locale === 'vi' ? 'Chế độ nhà phát triển' : 'Developer Mode']) {
      assert.ok(help.includes(name), name);
    }
    assert.deepEqual(setup.guides.map(guide => guide.id), ['coredevice', 'android', 'airplay']);
    assert.ok(setup.modes.some(mode => mode.id === 'android'));
    assert.match(dict.hero.subtitle, /iPhone/i);
    assert.match(dict.hero.subtitle, /Android/i);
    assert.deepEqual(download.packages.map(pkg => pkg.id), ['installer', 'portable', 'exe']);
    assert.match(download.checksumSub, /SHA-256/);
    assert.ok(performance.kpis.some(kpi => kpi.unit === 'FPS'));
    assert.ok(performance.conditionFootnote && performance.tableRows.length);
    assert.ok(dict.modes.tabs.cli.commands.some(item => item.command === 'idock doctor'));
  });
}
