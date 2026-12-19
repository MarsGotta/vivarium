// gdd:media-14 media-15
// Round 6, media (spaces): the practice guide takes pictures as blocks, like a document of the work, and an entry of the Cuaderno takes
// them as lines of its text, shown under it once it is saved.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { pngBase64 } from '../support/media.mjs';
import { DECISION, notebookSpace, openEntry, openNotebook, pressWhenReady } from '../support/notebook.mjs';
import { makeSpace, removeSpace, text } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, expandAll, openBranch, openWork, page } from '../support/ui.mjs';
import { showText } from '../support/document-views.mjs';

const GUIDE = 'practice/narrative-guide.md';
const PNG = pngBase64();

/** What Finder does with a file dropped on an element: a drop event carrying it. */
const dropOn = (browser, selector, name, type) =>
  browser.execute(
    (selector, name, type, png) => {
      const transfer = new DataTransfer();
      transfer.items.add(new File([Uint8Array.from(atob(png), (c) => c.charCodeAt(0))], name, { type }));
      const target = [...document.querySelectorAll(selector)].pop();
      const box = (target.children[0] ?? target).getBoundingClientRect();
      const init = { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: box.left + 10, clientY: box.bottom - 1 };
      target.dispatchEvent(new DragEvent('dragover', init));
      target.dispatchEvent(new DragEvent('drop', init));
    },
    selector,
    name,
    type,
    PNG,
  );

test('media-14 · a picture dropped on the practice guide arrives as a block, copied beside the guide and linked from its own line', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await expandAll(browser);
    await openBranch(browser, 'Parte (II)');
    await chooseFromSpaceMenu(browser, 'Guía de práctica');
    await page(browser, 'click', 'Crear la guía', null);
    // P19: the guide opens in its Vista; this check works in its text, which «Texto» shows.
    await showText(browser);
    await eventually(() => existsSync(path.join(space, GUIDE)), Boolean, { message: 'the guide created' });
    const seed = readFileSync(path.join(space, GUIDE), 'utf8');
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-practice .ProseMirror'))), Boolean, { message: 'the guide in the editor' });
    await dropOn(browser, 'vv-practice .ProseMirror', 'Mi mesa de trabajo.PNG', 'image/png');
    await eventually(() => browser.execute(() => document.querySelectorAll('vv-practice .vv-media').length), (count) => count === 1, { message: 'the picture block' });
    await eventually(() => browser.execute(() => document.querySelector('vv-practice .vv-media img')?.naturalWidth ?? 0), (width) => width > 0, { message: 'the picture loading' });
    await browser.execute(() => {
      const input = document.querySelector('vv-practice .vv-media-caption');
      input.focus();
      input.value = 'Mi mesa';
      input.dispatchEvent(new Event('input', { bubbles: true }));
    });
    const saved = await eventually(() => readFileSync(path.join(space, GUIDE), 'utf8'), (now) => now.includes('![Mi mesa]('), { timeout: 10_000, message: 'the guide saved with its picture' });
    assert.match(saved, /\n\n!\[Mi mesa\]\(narrative-guide\.assets\/mi-mesa-de-trabajo\.png\)\n/);
    assert.equal(saved.replace(/\n\n!\[Mi mesa\]\(narrative-guide\.assets\/mi-mesa-de-trabajo\.png\)(?=\n)/, ''), seed, 'what was there before is as it was');
    assert.ok(existsSync(path.join(space, 'practice/narrative-guide.assets/mi-mesa-de-trabajo.png')));
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('media-15 · a Cuaderno entry shows no Markdown in its text box; its pictures stand under it at once, with a description and a «Quitar», and are written between the paragraphs when it is saved', async () => {
  const space = notebookSpace();
  const file = path.join(space, DECISION);
  const assets = path.join(space, 'tidewater/notebook/decisions/nora-ya-no-cuenta-barcas.assets');
  mkdirSync(assets, { recursive: true });
  writeFileSync(path.join(assets, 'faro.png'), Buffer.from(PNG, 'base64'));
  const original = readFileSync(file, 'utf8').trimEnd();
  writeFileSync(file, `${original}\n\n![Faro](nora-ya-no-cuenta-barcas.assets/faro.png)\n\nUn último párrafo.\n`);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openWork(browser);
    await openNotebook(browser);
    await openEntry(browser, 'Nora ya no cuenta barcas');
    const box = () => browser.execute(() => [...document.querySelectorAll('vv-notebook-entry textarea')].pop().value);
    const shown = await box();
    assert.ok(shown.endsWith('Un último párrafo.'), shown);
    assert.equal(/!\[|\.assets|\]\(/.test(shown), false, 'no Markdown in the text box');
    const strip = () => browser.execute(() => [...document.querySelectorAll('vv-notebook-entry .entry-media figure')].map((f) => ({ caption: f.querySelector('.vv-media-caption').value, loaded: f.querySelector('img') ? f.querySelector('img').naturalWidth > 0 : null })));
    assert.deepEqual(await eventually(strip, (items) => items.length === 1 && items[0].loaded === true, { message: 'the picture under the text' }), [{ caption: 'Faro', loaded: true }]);
    const before = readFileSync(file, 'utf8');
    await dropOn(browser, 'vv-notebook-entry textarea', 'Faro de noche.jpg', 'image/jpeg');
    await eventually(strip, (items) => items.length === 2, { message: 'the dropped picture under the text at once' });
    assert.equal(readFileSync(file, 'utf8'), before, 'nothing is written until the author saves');
    await browser.execute(() => {
      const fields = document.querySelectorAll('vv-notebook-entry .entry-media .vv-media-caption');
      fields[1].focus();
      fields[1].value = 'Faro de noche';
      fields[1].dispatchEvent(new Event('input', { bubbles: true }));
    });
    // Each item has its own «Quitar» at its corner, and its description field shows even while it is empty.
    await eventually(strip, (items) => items.length === 2 && items.every((item) => item.loaded === true), { message: 'both pictures loaded' });
    const attached = await browser.execute(() => [...document.querySelectorAll('vv-notebook-entry .entry-media figure')].map((f) => { const fig = f.getBoundingClientRect(); const x = f.querySelector('.vv-media-remove').getBoundingClientRect(); return x.top - fig.top >= 0 && x.top - fig.top <= 12 && fig.right - x.right >= 0 && fig.right - x.right <= 12; }));
    assert.deepEqual(attached, [true, true], 'each Quitar sits at the top-right corner of its own item');
    assert.ok(await browser.execute(() => getComputedStyle(document.querySelectorAll('vv-notebook-entry .entry-media .vv-media-caption')[0], '::placeholder').color !== 'rgba(0, 0, 0, 0)'), 'an empty description shows its field');
    await browser.execute(() => document.querySelector('vv-notebook-entry .vv-media-remove').click());
    await eventually(strip, (items) => items.length === 1 && items[0].caption === 'Faro de noche', { message: 'the first picture taken away' });
    await pressWhenReady(browser, 'Guardar');
    const saved = await eventually(() => readFileSync(file, 'utf8'), (now) => now.includes('faro-de-noche'), { message: 'the entry saved' });
    assert.equal(saved, `${original}\n\nUn último párrafo.\n\n![Faro de noche](nora-ya-no-cuenta-barcas.assets/faro-de-noche.jpg)\n`);
    assert.ok(existsSync(path.join(assets, 'faro-de-noche.jpg')));
    await dropOn(browser, 'vv-notebook-entry textarea', 'nota.pdf', 'application/pdf');
    const said = await eventually(() => browser.execute(() => document.querySelector('.vv-media-note')?.textContent ?? null), Boolean, { message: 'the line that says why' });
    assert.equal(said, 'Este tipo de archivo no se puede mostrar. Puedes añadir imágenes, audio y vídeo.');
  } finally {
    await app.close();
    removeSpace(space);
  }
});
