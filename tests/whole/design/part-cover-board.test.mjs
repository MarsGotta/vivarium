// gdd:part-cover-1 part-cover-3 part-cover-4 — The header image of a part (its banner, its actions, its description, the line of a drop and the
// line of the publish step) matches EstadosCabecera.dc.html and its dark twin.
//
// Each test renders the artboard in WebKit at 1440×900, opens part 2 in the app, in the same appearance, with a header image its front matter
// names, and compares what the drawing decides in both: width, height cap, radius, the corner actions, the description's type and ink, the
// moss line of a drop and the row of the publish step.
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { pngBase64 } from '../support/media.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makePublishSpace, openDialogFromTitleBar, openPart2 } from '../support/publish.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const look = `const look = (el, props) => {
  if (!el) return null;
  const css = getComputedStyle(el);
  return Object.fromEntries(props.map((name) => [name, name === 'fontFamily' ? css[name].split(',')[0].replaceAll('"', '') : css[name]]));
};
const q = (selector) => document.querySelector(selector);`;

/** What the drawing decides of a banner and its actions, read from the banner `root` names. */
const banner = (root) => `(function () {
  ${look}
  const fig = q(${JSON.stringify(root)});
  const within = (selector) => fig?.querySelector(selector) ?? null;
  const css = (el, props) => (el ? look(el, props) : null);
  const text = ['fontSize', 'lineHeight', 'fontWeight', 'fontFamily', 'color'];
  return {
    figure: css(fig, ['maxWidth', 'marginBottom', 'display']),
    frame: css(within('.frame'), ['display', 'justifyContent', 'borderTopLeftRadius']),
    image: css(within('img'), ['display', 'maxHeight', 'maxWidth', 'borderTopLeftRadius']),
    acts: css(within('.acts'), ['position', 'top', 'right', 'columnGap', 'paddingTop', 'paddingLeft', 'borderTopLeftRadius', 'backgroundColor', 'boxShadow']),
    action: css(within('.acts button'), [...text, 'paddingTop', 'paddingLeft', 'borderTopLeftRadius', 'backgroundColor']),
    caption: css(within('.vv-media-caption'), [...text, 'textAlign', 'marginTop', 'paddingLeft']),
  };
})()`;

const DROP = `(function () {
  ${look}
  return look(q('.part'), ['boxShadow']);
})()`;

const LINE = `(function () {
  ${look}
  const inner = q('.cover-line ki-button')?.shadowRoot?.querySelector('button');
  return {
    line: look(q('.cover-line'), ['display', 'columnGap', 'marginTop', 'color', 'fontSize', 'lineHeight']),
    icon: look(q('.cover-line ki-icon'), ['width', 'height']),
    button: inner ? { color: getComputedStyle(inner).color } : null,
    oneLine: (() => { const b = q('.cover-line ki-button'); return b ? b.getBoundingClientRect().height < 40 : null; })(),
  };
})()`;

for (const [appearance, board] of [['Light', 'EstadosCabecera'], ['Dark', 'OscuroEstadosCabecera']]) {
  test(`part-cover-1 part-cover-3 part-cover-4 · in the ${appearance.toLowerCase()} appearance the header image of a part matches ${board}.dc.html`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      const { page: artboard } = await renderer.render(board, { width: 1440, height: 1100 });
      // The banner with its actions is the first drawing and the one with a description the second: the actions only in the first.
      drawn = {
        banner: await artboard.evaluate(banner('#b-cover')),
        described: await artboard.evaluate(banner('#b-described')),
        drop: await artboard.evaluate(DROP),
        line: await artboard.evaluate(LINE),
      };
    } finally {
      await renderer.close();
    }
    const space = makePublishSpace();
    const folder = path.join(space, path.dirname(PART_2), 'part-2.assets');
    mkdirSync(folder, { recursive: true });
    writeFileSync(path.join(folder, 'faro.png'), Buffer.from(pngBase64(), 'base64'));
    const file = path.join(space, PART_2);
    const source = readFileSync(file, 'utf8');
    writeFileSync(file, source.replace('\n---\n', '\nx-vivarium-cover: "part-2.assets/faro.png"\n---\n'));
    let app;
    try {
      app = await launchApp(space, { appearance: appearance.toLowerCase(), env: { VIVARIUM_DEBUG_NOW: '2026-12-18T12:00:00Z' } });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openPart2(browser);
      await eventually(() => browser.execute(`return Boolean(document.querySelector('.vv-part-cover img')?.naturalWidth)`), Boolean, { message: 'the header image' });
      await eventually(() => browser.execute(`return document.fonts.status`), (status) => status === 'loaded', { message: 'the fonts' });
      // The actions show when the pointer is on the banner; the drawing shows them, so they are read as shown.
      await browser.execute(`document.querySelectorAll('.vv-part-cover .acts').forEach((acts) => { acts.style.opacity = '1'; })`);
      const shown = await browser.execute(`return (${banner('.vv-part-cover')})`);
      // With a description the caption shows under the picture and the actions need not.
      await browser.execute(`document.querySelector('.vv-part-cover .acts button:nth-child(2)').click()`);
      const described = await browser.execute(`return (${banner('.vv-part-cover')})`);
      await browser.execute(`const zone = document.querySelector('.part'); const transfer = new DataTransfer(); transfer.items.add(new File([new Uint8Array([1])], 'a.png', { type: 'image/png' })); zone.dispatchEvent(new DragEvent('dragover', { bubbles: true, cancelable: true, dataTransfer: transfer }));`);
      const drop = await browser.execute(`return (${DROP})`);
      await browser.execute(`document.querySelector('.part').dispatchEvent(new DragEvent('dragleave', { bubbles: true }))`);
      await openDialogFromTitleBar(browser);
      await eventually(() => browser.execute(`return Boolean(document.querySelector('.cover-line'))`), Boolean, { message: 'the line of the publish step' });
      const line = await browser.execute(`return (${LINE})`);
      assert.deepEqual({ ...shown, caption: null }, { ...drawn.banner, caption: null }, `the banner: ${JSON.stringify({ shown, drawn: drawn.banner })}`);
      assert.deepEqual(drop, drawn.drop, `the drop: ${JSON.stringify({ drop, drawn: drawn.drop })}`);
      assert.deepEqual(line, drawn.line, `the line: ${JSON.stringify({ line, drawn: drawn.line })}`);
      assert.deepEqual(described.caption, drawn.described.caption, `the description: ${JSON.stringify({ app: described.caption, drawn: drawn.described.caption })}`);
    } finally {
      await app?.close();
      removeSpace(space);
    }
  });
}
