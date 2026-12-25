// Regenerates every app icon from mark.svg and mark-small.svg, with the colours of LogoCopaTamanos and LogoCopaEstados.
// Needs gdd/checks installed (its Playwright and WebKit) and macOS's iconutil.
//   node design/logo/render.mjs
import { execFileSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { webkit } from '../../gdd/checks/lib/drivers.mjs';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const ROOT = path.join(HERE, '..', '..');
const ICONS = path.join(ROOT, 'src-tauri', 'icons');
const PHONE = path.join(ROOT, 'mobile', 'assets');

/** The ground, the paragraph and the light word of the app's icon (the tokens --vv-logo-*); tinted is grey for the system to colour. */
const LIGHT = { ground: '#1e201c', copa: '#fafaf7', word: '#a0beaa' };
const DARK = { ground: '#161714', copa: '#e6e5dd', word: '#88b897' };
const TINTED = { ground: '#1d1d1d', copa: '#fafafa', word: '#8c8c8c' };

const rects = (file) => readFileSync(path.join(HERE, file), 'utf8').match(/<rect[^>]*\/>/g);
const paint = (list, { copa, word }) => list.map((rect) => rect.replace('<rect', `<rect fill="${rect.includes('light') ? word : copa}"`)).join('');

/** The tile: the mark at 70 % on its ground. `inset` and `radius` are in the 100-point square of the tile. */
function tile({ size, colours, inset = 0, radius = 0, small = false }) {
  const side = 100 - 2 * inset;
  const mark = paint(rects(small ? 'mark-small.svg' : 'mark.svg'), colours);
  return `<svg xmlns="http://www.w3.org/2000/svg" width="${size}" height="${size}" viewBox="0 0 100 100" style="display:block">`
    + `<rect x="${inset}" y="${inset}" width="${side}" height="${side}" rx="${(side * radius) / 100}" fill="${colours.ground}"/>`
    + `<g transform="translate(${inset + side * 0.15} ${inset + side * 0.15}) scale(${side * 0.007})">${mark}</g></svg>`;
}

/** macOS's grid: the rounded tile takes 824 of 1024 points. */
const MAC = { inset: (100 / 1024) * 100, radius: 22.6, colours: LIGHT };

async function png(page, file, options) {
  await page.setViewportSize({ width: options.size, height: options.size });
  await page.setContent(`<body style="margin:0">${tile(options)}</body>`);
  await page.screenshot({ path: file, omitBackground: true });
}

/** The .icns for the Mac before the layered icon: up to 32 points it takes the three-line drawing. */
async function icns(page) {
  const work = mkdtempSync(path.join(tmpdir(), 'vivarium-iconset-'));
  const set = path.join(work, 'icon.iconset');
  mkdirSync(set);
  for (const points of [16, 32, 128, 256, 512]) {
    for (const scale of [1, 2]) {
      const name = `icon_${points}x${points}${scale === 2 ? '@2x' : ''}.png`;
      await png(page, path.join(set, name), { ...MAC, size: points * scale, small: points <= 32 });
    }
  }
  execFileSync('iconutil', ['-c', 'icns', set, '-o', path.join(ICONS, 'icon.icns')]);
  rmSync(work, { recursive: true, force: true });
}

/** The two layers of the Icon Composer document: the system draws the ground, the shape and the appearances (icon.json). */
function layers() {
  const mark = rects('mark.svg');
  for (const [name, list, colour] of [
    ['copa', mark.filter((rect) => !rect.includes('light')), LIGHT.copa],
    ['palabra', mark.filter((rect) => rect.includes('light')), LIGHT.word],
  ]) {
    const drawn = list.map((rect) => rect.replace('<rect', `<rect fill="${colour}"`)).join('\n    ');
    writeFileSync(path.join(ICONS, 'Vivarium.icon', 'Assets', `${name}.svg`),
      `<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 1024 1024">\n`
      + `  <g transform="translate(153.6 153.6) scale(7.168)">\n    ${drawn}\n  </g>\n</svg>\n`);
  }
}

const browser = await webkit.launch();
try {
  const page = await browser.newPage({ deviceScaleFactor: 1 });
  await png(page, path.join(ICONS, 'icon.png'), { ...MAC, size: 1024 });
  await icns(page);
  layers();
  for (const [name, colours] of [['light', LIGHT], ['dark', DARK], ['tinted', TINTED]]) {
    await png(page, path.join(PHONE, `icon-${name}.png`), { size: 1024, colours });
  }
} finally {
  await browser.close();
}
