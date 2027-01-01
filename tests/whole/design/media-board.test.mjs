// gdd:media-5 media-7 media-10 media-11 — The picture, sound, missing file, drop line, refusal line and viewer of a document match
// EstadosMedia.dc.html and its dark twin: spacing, radius, the description's type and ink, the quiet box of a missing file, the moss
// line of a drop, and the dark line that says why a file was not added.
//
// The row of a sound is the one exception: InsertarBloques, drawn on 24 December 2026, draws it as a card with a line round it,
// and the newer board rules.
//
// Each test renders the artboard in WebKit at 1440×900, opens a root of the work in the app in the same appearance with a picture, a
// sound and a link to a file that is not there, drops a file that is refused and drags one over the text, and compares what the drawing
// decides in both.
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { DECISION, notebookSpace, openEntry, openNotebook } from '../support/notebook.mjs';
import { NORA, ROOTS } from '../support/roots.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, openWork, page } from '../support/ui.mjs';
import { pngBase64, silence } from '../support/media.mjs';

/** What the drawing decides of each piece, read inside the app's page or the artboard's. */
const MEASURE = `(function () {
  const look = (el, props) => {
    if (!el) return null;
    const css = getComputedStyle(el);
    return Object.fromEntries(props.map((name) => [name, name === 'fontFamily' ? css[name].split(',')[0].replaceAll('"', '') : css[name]]));
  };
  const q = (selector) => document.querySelector(selector);
  const box = ['marginTop', 'marginBottom', 'borderTopLeftRadius'];
  // How much of its figure's width a box takes, in hundredths.
  const share = (el) => el && Math.round(el.getBoundingClientRect().width / el.closest('.vv-media').getBoundingClientRect().width * 100);
  const text = ['fontSize', 'lineHeight', 'fontWeight', 'fontFamily', 'color'];
  return {
    figure: look(q('.vv-media'), [...box, 'maxWidth']),
    image: look(q('.vv-media-open img'), ['display', 'borderTopLeftRadius']),
    caption: look(q('.vv-media-caption'), [...text, 'textAlign', 'paddingTop', 'paddingLeft', 'marginTop', 'backgroundColor', 'borderTopWidth']),
    audio: look(q('.vv-audio'), ['display', 'height', 'columnGap', 'backgroundColor', 'borderTopLeftRadius', 'paddingLeft']),
    play: look(q('.vv-audio-play'), ['width', 'height', 'color', 'borderTopLeftRadius']),
    track: look(q('.vv-audio-track'), ['height', 'borderTopLeftRadius']),
    time: look(q('.vv-audio-time'), ['color', 'fontSize', 'lineHeight', 'fontFamily']),
    missing: look(q('.vv-media-missing'), [...text, 'paddingTop', 'paddingLeft', 'borderTopStyle', 'borderTopWidth', 'borderTopLeftRadius', 'backgroundColor', 'display', 'columnGap']),
    missingShare: share(q('.vv-media-missing')),
    drop: look(q('.vv-media-drop'), ['height', 'backgroundColor', 'marginTop', 'borderTopLeftRadius']),
    note: look(q('.vv-media-note'), [...text, 'paddingTop', 'paddingLeft', 'borderTopLeftRadius', 'backgroundColor', 'boxShadow']),
    viewer: look(q('.vv-media-viewer-image'), ['display', 'objectFit', 'borderTopLeftRadius']),
  };
})()`;

/** The row of a sound as InsertarBloques draws it (the parent of its button), and as the app draws it. */
const SOUND = ['display', 'alignItems', 'columnGap', 'paddingTop', 'paddingLeft', 'borderTopWidth', 'borderTopColor', 'borderTopLeftRadius', 'backgroundColor'];
const soundRow = (selector) => `(function () {
  const found = document.querySelector(${JSON.stringify(selector)});
  const css = found && getComputedStyle(${JSON.stringify(selector)}.startsWith('ki-') ? found.parentElement : found);
  return css && Object.fromEntries(${JSON.stringify(SOUND)}.map((name) => [name, css[name]]));
})()`;

/** The contrast of two colours as the page computes them (`rgb(...)` or `rgba(...)`), by the WCAG formula. */
function ratio(a, b) {
  const light = (css) => {
    const [r, g, bl] = css.match(/[\d.]+/g).slice(0, 3).map((value) => {
      const channel = Number(value) / 255;
      return channel <= 0.03928 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
    });
    return 0.2126 * r + 0.7152 * g + 0.0722 * bl;
  };
  const [high, low] = [light(a), light(b)].sort((x, y) => y - x);
  return (high + 0.05) / (low + 0.05);
}

/** What Finder does while files are dragged over the text, or dropped on it. */
const dragFile = (browser, name, type, drop) =>
  browser.execute(
    (name, type, drop) => {
      const transfer = new DataTransfer();
      transfer.items.add(new File([new Uint8Array([1, 2, 3])], name, { type }));
      const text = document.querySelector('.ProseMirror');
      const block = [...text.children].find((child) => child.tagName === 'P');
      const at = block.getBoundingClientRect();
      const init = { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: at.left + 20, clientY: at.bottom - 2 };
      text.dispatchEvent(new DragEvent('dragover', init));
      if (drop) text.dispatchEvent(new DragEvent('drop', init));
    },
    name,
    type,
    drop,
  );

for (const [appearance, board] of [['Light', 'EstadosMedia'], ['Dark', 'OscuroEstadosMedia']]) {
  test(`media-5 media-7 media-10 media-11 · in the ${appearance.toLowerCase()} appearance the pieces of a document's media match ${board}.dc.html`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    let sound;
    try {
      const { page: artboard } = await renderer.render(board, { width: 1440, height: 1180 });
      drawn = await artboard.evaluate(MEASURE);
      const blocks = await renderer.render(appearance === 'Dark' ? 'OscuroInsertarBloques' : 'InsertarBloques', { height: 1600 });
      sound = await blocks.page.evaluate(soundRow('ki-icon-button[label="Reproducir"]'));
    } finally {
      await renderer.close();
    }
    const space = makeSpace({ additions: [['roots', ROOTS]] });
    const assets = path.join(space, ROOTS, 'characters/nora-vance.assets');
    mkdirSync(assets, { recursive: true });
    writeFileSync(path.join(assets, 'ventana.png'), Buffer.from(pngBase64(), 'base64'));
    writeFileSync(path.join(assets, 'voz.wav'), silence());
    const file = path.join(space, NORA);
    const source = readFileSync(file, 'utf8');
    writeFileSync(
      file,
      `${source.trimEnd()}\n\n![Nora en la ventana](nora-vance.assets/ventana.png)\n\n[Cómo suena cuando miente](nora-vance.assets/voz.wav)\n\n![Nora en la ventana](nora-vance.assets/falta.jpg)\n\nUn párrafo para soltar encima.\n`,
    );
    let app;
    try {
      app = await launchApp(space, { appearance: appearance.toLowerCase() });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openWork(browser);
      await page(browser, 'click', 'Raíces', 'navigator');
      await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (hits) => hits.length > 0, { message: 'the root in the navigator' });
      await page(browser, 'click', 'Nora Vance', 'navigator');
      await eventually(() => browser.execute(`return document.querySelectorAll('.vv-media').length`), (count) => count === 3, { message: 'the three media blocks' });
      await eventually(() => browser.execute(`return document.fonts.status`), (status) => status === 'loaded', { message: 'the fonts' });
      await eventually(() => browser.execute(`return !!document.querySelector('.vv-media-missing')`), Boolean, { message: 'the missing file to show its place' });
      await dragFile(browser, 'a.png', 'image/png', false);
      await eventually(() => browser.execute(`return !!document.querySelector('.vv-media-drop')`), Boolean, { message: 'the line of the drop' });
      const midway = await browser.execute(`return (${MEASURE})`);
      await dragFile(browser, 'nota.pdf', 'application/pdf', true);
      await eventually(() => browser.execute(`return !!document.querySelector('.vv-media-note')`), Boolean, { message: 'the line that says why' });
      await browser.execute(`document.querySelector('.vv-media-open').click()`);
      await eventually(() => browser.execute(`return !!document.querySelector('.vv-media-viewer-image')`), Boolean, { message: 'the viewer' });
      // The line of the drop goes with the drop: it is read while the file is over the text.
      const made = { ...(await browser.execute(`return (${MEASURE})`)), drop: midway.drop };
      // The drawing shows a film and the app of this check holds none: it is compared where the app has one.
      for (const part of ['time', 'play']) assert.ok(ratio(made[part].color, made.audio.backgroundColor) >= 4.5, `the sound's ${part} reads at ${ratio(made[part].color, made.audio.backgroundColor).toFixed(2)}:1`);
      assert.deepEqual(await browser.execute(`return ${soundRow('.vv-audio')}`), sound, 'the row of a sound');
      for (const measured of [made, drawn]) {
        delete measured.audio;
        delete measured.play;
      }
      assert.deepEqual(made, drawn, `the pieces: ${JSON.stringify({ made, drawn })}`);
    } finally {
      await app?.close();
      removeSpace(space);
    }
  });
}

/** What the drawing decides of the pictures an entry of the Cuaderno shows under its text. */
const MEASURE_ENTRY = `(function () {
  const look = (el, props) => {
    if (!el) return null;
    const css = getComputedStyle(el);
    return Object.fromEntries(props.map((name) => [name, name === 'fontFamily' ? css[name].split(',')[0].replaceAll('"', '') : css[name]]));
  };
  const q = (selector) => document.querySelector(selector);
  return {
    figure: look(q('.entry-media .vv-media'), ['marginTop', 'marginBottom', 'borderTopLeftRadius']),
    image: look(q('.entry-media .vv-media-open img'), ['display', 'borderTopLeftRadius']),
    caption: look(q('.entry-media .vv-media-caption'), ['fontSize', 'lineHeight', 'fontWeight', 'fontFamily', 'color', 'textAlign', 'marginTop']),
    remove: look(q('.vv-media-remove'), ['position', 'top', 'right', 'width', 'height', 'color', 'backgroundColor', 'borderTopLeftRadius']),
    placeholder: (() => { const field = q('.entry-media .vv-media-caption'); return field ? getComputedStyle(field, '::placeholder').color : null; })(),
    add: look(q('.entry-media-add'), ['display', 'columnGap', 'marginTop']),
    // One line of words: a button that breaks them is higher than the one drawn.
    addButton: (() => { const button = q('.entry-media-add ki-button'); const inner = button?.shadowRoot?.querySelector('button'); return inner ? { color: getComputedStyle(inner).color, height: button.getBoundingClientRect().height } : null; })(),
  };
})()`;

for (const [appearance, board] of [['Light', 'EstadosMedia'], ['Dark', 'OscuroEstadosMedia']]) {
  test(`media-15 · in the ${appearance.toLowerCase()} appearance the pictures of a Cuaderno entry match ${board}.dc.html`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      const { page: artboard } = await renderer.render(board, { width: 1440, height: 1180 });
      drawn = await artboard.evaluate(MEASURE_ENTRY);
    } finally {
      await renderer.close();
    }
    const space = notebookSpace();
    const folder = path.join(space, 'tidewater/notebook/decisions/nora-ya-no-cuenta-barcas.assets');
    mkdirSync(folder, { recursive: true });
    writeFileSync(path.join(folder, 'faro.png'), Buffer.from(pngBase64(), 'base64'));
    const file = path.join(space, DECISION);
    writeFileSync(file, `${readFileSync(file, 'utf8').trimEnd()}\n\n![Faro de noche](nora-ya-no-cuenta-barcas.assets/faro.png)\n`);
    let app;
    try {
      app = await launchApp(space, { appearance: appearance.toLowerCase() });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openWork(browser);
      await openNotebook(browser);
      await openEntry(browser, 'Nora ya no cuenta barcas');
      await eventually(() => browser.execute(`return document.querySelectorAll('.entry-media .vv-media-open img').length`), (count) => count === 1, { message: 'the picture under the text' });
      await eventually(() => browser.execute(`return document.fonts.status`), (status) => status === 'loaded', { message: 'the fonts' });
      const made = await browser.execute(`return (${MEASURE_ENTRY})`);
      const leaf = await browser.execute(`let el = document.querySelector('.entry-media-add'); while (el && getComputedStyle(el).backgroundColor === 'rgba(0, 0, 0, 0)') el = el.parentElement; return el ? getComputedStyle(el).backgroundColor : 'rgb(255, 255, 255)'`);
      const wash = await browser.execute(`const probe = document.createElement('div'); probe.style.background = 'var(--vv-leaf)'; document.querySelector('vv-notebook-entry').append(probe); const color = getComputedStyle(probe).backgroundColor; probe.remove(); return color;`);
      assert.ok(ratio(made.addButton.color, wash) >= 4.5, `«Añadir imagen o archivo» reads at ${ratio(made.addButton.color, wash).toFixed(2)}:1 on the leaf wash ${wash}`);
      assert.ok(ratio(made.addButton.color, leaf) >= 4.5, `«Añadir imagen o archivo» reads at ${ratio(made.addButton.color, leaf).toFixed(2)}:1 on ${leaf}`);
      assert.deepEqual(made, drawn, `the entry: ${JSON.stringify({ made, drawn })}`);
    } finally {
      await app?.close();
      removeSpace(space);
    }
  });
}

/** How the viewer of EstadosMedia stands around its picture: the band of the title, the foot, «Cerrar el visor» and an arrow. */
const VIEWER = `(function () {
  const app = document.querySelector('.vv-media-viewer');
  const frame = (app ? app.shadowRoot.querySelector('dialog') : document.querySelector('#b-viewer')).getBoundingClientRect();
  const picture = document.querySelector(app ? '.vv-media-viewer-image' : '#b-viewer img').getBoundingClientRect();
  const close = document.querySelector(app ? '.vv-viewer-close' : '#b-viewer .foot');
  const words = document.createRange();
  words.selectNodeContents([...close.childNodes].find((node) => node.nodeType === 3 && node.data.trim()));
  const inner = (el) => el.shadowRoot?.querySelector('[part~="button"]') ?? el;
  const text = getComputedStyle(inner(close));
  const arrow = inner(document.querySelector(app ? '.vv-viewer-previous' : '#b-viewer .arrow'));
  const round = getComputedStyle(arrow);
  const at = arrow.getBoundingClientRect();
  return {
    lengths: [picture.top - frame.top, frame.bottom - picture.bottom, frame.right - words.getBoundingClientRect().right, at.left - frame.left].map(Math.round),
    words: [text.fontSize, text.fontWeight, text.color],
    arrow: [Math.round(at.width), Math.round(at.height), parseFloat(round.borderTopLeftRadius) >= at.width / 2 || round.borderTopLeftRadius === '50%', round.backgroundColor, round.boxShadow, round.color],
    border: round.borderTopStyle === 'none' ? '0px' : round.borderTopWidth,
  };
})()`;

for (const [appearance, board] of [['Light', 'EstadosMedia'], ['Dark', 'OscuroEstadosMedia']]) {
  test(`media-10 · in the ${appearance.toLowerCase()} appearance the title, the foot and the arrows of the viewer match ${board}.dc.html`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      const { page: artboard } = await renderer.render(board, { width: 1440, height: 1180 });
      drawn = await artboard.evaluate(VIEWER);
    } finally {
      await renderer.close();
    }
    const space = makeSpace({ additions: [['roots', ROOTS]] });
    const assets = path.join(space, ROOTS, 'characters/nora-vance.assets');
    mkdirSync(assets, { recursive: true });
    for (const name of ['una.png', 'otra.png']) writeFileSync(path.join(assets, name), Buffer.from(pngBase64(), 'base64'));
    const file = path.join(space, NORA);
    // Two pictures in her gallery, which the viewer goes through with its arrows.
    writeFileSync(file, readFileSync(file, 'utf8').replace('---\n', '---\nx-vivarium-media:\n  - file: "nora-vance.assets/una.png"\n  - file: "nora-vance.assets/otra.png"\n'));
    let app;
    try {
      app = await launchApp(space, { appearance: appearance.toLowerCase() });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openWork(browser);
      await page(browser, 'click', 'Raíces', 'navigator');
      await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (hits) => hits.length > 0, { message: 'the root in the navigator' });
      await page(browser, 'click', 'Nora Vance', 'navigator');
      await eventually(() => browser.execute(`return document.querySelectorAll('vv-root-gallery button.tile-open').length`), (count) => count === 2, { message: 'the two pictures' });
      await browser.execute(`document.querySelector('vv-root-gallery button.tile-open').click()`);
      // The dialog opens by growing a little: it is measured once it is still.
      const made = await eventually(async () => {
        await browser.pause(400);
        return browser.execute(`return document.querySelector('.vv-viewer-previous') && (${VIEWER})`);
      }, Boolean, { message: 'the viewer and its arrows' });
      const near = made.lengths.every((length, index) => Math.abs(length - drawn.lengths[index]) <= 1);
      assert.deepEqual(near ? { ...made, lengths: drawn.lengths } : made, drawn);
    } finally {
      await app?.close();
      removeSpace(space);
    }
  });
}
