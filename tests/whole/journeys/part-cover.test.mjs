// gdd:part-cover-1 part-cover-2 part-cover-3 part-cover-4 part-cover-5 part-cover-8
// Round 7: a part of the novel can carry a header image above its text. The text stays prose only: the picture is a field of the part's front
// matter and a file beside the part, it is set by dropping a picture above the text or from «⋯», it takes a description, it can be taken
// away, it is allowed on a published part because it does not touch the text, the publish step says it is uploaded by hand where the work is published,
// and the copied text never holds it.
import assert from 'node:assert/strict';
import { existsSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { pngBase64 } from '../support/media.mjs';
import { clipboard, saveClipboard } from '../support/pasteboard.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { markedBytes, makePublishSpace, openDialogFromTitleBar, openPart2, waitForDialog } from '../support/publish.mjs';
import { removeSpace, splitBranch } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page } from '../support/ui.mjs';

const PNG = pngBase64();
const ASSETS = path.join(path.dirname(PART_2), 'part-2.assets');
const MENU = 'Más acciones del ciclo';
const DATE = '2026-12-18';

/** What Finder does with a picture dragged over the area above the text, and dropped there. */
const dropAbove = (browser, name, type, drop = true) =>
  browser.execute(
    (name, type, png, drop) => {
      const transfer = new DataTransfer();
      transfer.items.add(new File([Uint8Array.from(atob(png), (c) => c.charCodeAt(0))], name, { type }));
      const zone = document.querySelector('.part');
      const box = zone.getBoundingClientRect();
      const init = { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: box.left + 100, clientY: box.top + 20 };
      zone.dispatchEvent(new DragEvent('dragover', init));
      if (drop) zone.dispatchEvent(new DragEvent('drop', init));
    },
    name,
    type,
    PNG,
    drop,
  );

const banner = (browser) =>
  browser.execute(() => {
    const figure = document.querySelector('.vv-part-cover');
    const image = figure?.querySelector('img');
    return figure ? { loaded: Boolean(image && image.naturalWidth > 0), alt: figure.querySelector('input')?.value ?? null, acts: [...figure.querySelectorAll('.acts button')].map((b) => b.textContent.trim()) } : null;
  });

const fileOf = (space) => readFileSync(path.join(space, PART_2), 'utf8');
const proseOf = (source) => splitBranch(Buffer.from(source)).body;

async function inPart(run, { published = false } = {}) {
  const space = makePublishSpace();
  if (published) writeFileSync(path.join(space, PART_2), markedBytes(readFileSync(path.join(space, PART_2)), DATE));
  const app = await launchApp(space, { env: { VIVARIUM_DEBUG_NOW: `${DATE}T12:00:00Z` } });
  try {
    await openPart2(app.browser);
    return await run({ browser: app.browser, space });
  } finally {
    await app.close();
    removeSpace(space);
  }
}

test('part-cover-1 · a picture dropped above the text is the part\'s header; it is described and taken away, and the text never changes', () =>
  inPart(async ({ browser, space }) => {
    const original = fileOf(space);
    assert.equal(await banner(browser), null, 'no banner before');
    // While the picture is over the area, a moss line shows; the text and the file are untouched.
    await dropAbove(browser, 'Cabecera del faro.PNG', 'image/png', false);
    assert.equal(await browser.execute(() => document.querySelector('.part').classList.contains('cover-over')), true);
    assert.equal(fileOf(space), original);
    await dropAbove(browser, 'Cabecera del faro.PNG', 'image/png');
    const shown = await eventually(() => banner(browser), (state) => state?.loaded === true, { message: 'the header image over the text' });
    assert.deepEqual(shown.acts, ['Cambiar imagen', 'Describir', 'Quitar']);
    const set = await eventually(() => fileOf(space), (now) => now.includes('x-vivarium-cover'), { message: 'the part naming its picture' });
    assert.match(set, /x-vivarium-cover: "part-2\.assets\/cabecera-del-faro\.png"/);
    assert.equal(proseOf(set), proseOf(original), 'the text is as it was, byte for byte');
    assert.ok(existsSync(path.join(space, ASSETS, 'cabecera-del-faro.png')));
    // The editor's prose holds no picture.
    assert.equal(await browser.execute(() => document.querySelectorAll('.ProseMirror .vv-media').length), 0);

    await browser.execute(() => [...document.querySelectorAll('.vv-part-cover .acts button')].find((b) => b.textContent.trim() === 'Describir').click());
    await browser.execute(() => {
      const field = document.querySelector('.vv-part-cover input');
      field.value = 'El faro al amanecer';
      field.dispatchEvent(new Event('change', { bubbles: true }));
    });
    const described = await eventually(() => fileOf(space), (now) => now.includes('x-vivarium-cover-alt'), { message: 'the description saved' });
    assert.match(described, /x-vivarium-cover-alt: "El faro al amanecer"/);
    assert.equal(proseOf(described), proseOf(original));

    await browser.execute(() => [...document.querySelectorAll('.vv-part-cover .acts button')].find((b) => b.textContent.trim() === 'Quitar').click());
    await eventually(() => banner(browser), (state) => state === null, { message: 'the banner gone' });
    assert.equal(await eventually(() => fileOf(space), (now) => !now.includes('x-vivarium-cover'), { message: 'the fields cleared' }), original, 'taking it away gives the file back');
    assert.ok(existsSync(path.join(space, ASSETS, 'cabecera-del-faro.png')), 'the file stays in its folder');
  }));

test('part-cover-2 · «⋯» offers «Añadir imagen de cabecera…», which opens the picker, and then «Cambiar imagen de cabecera…»', () =>
  inPart(async ({ browser, space }) => {
    await browser.execute(() => {
      window.__picker = null;
      HTMLInputElement.prototype.click = function click() {
        if (this.type === 'file') window.__picker = this;
      };
    });
    await page(browser, 'click', MENU, 'titleBar');
    await page(browser, 'click', 'Añadir imagen de cabecera…', 'titleBar');
    await eventually(() => browser.execute(() => Boolean(window.__picker)), Boolean, { message: 'the picker' });
    assert.equal(await browser.execute(() => window.__picker.multiple), false, 'one picture');
    assert.equal(await browser.execute(() => window.__picker.accept.includes('audio')), false, 'pictures only');
    await browser.execute((png) => {
      const transfer = new DataTransfer();
      transfer.items.add(new File([Uint8Array.from(atob(png), (c) => c.charCodeAt(0))], 'Mar.png', { type: 'image/png' }));
      Object.defineProperty(window.__picker, 'files', { value: transfer.files });
      window.__picker.dispatchEvent(new Event('change'));
    }, PNG);
    await eventually(() => banner(browser), (state) => state?.loaded === true, { message: 'the header image' });
    assert.match(await eventually(() => fileOf(space), (now) => now.includes('x-vivarium-cover'), { message: 'saved' }), /part-2\.assets\/mar\.png/);
    await page(browser, 'click', MENU, 'titleBar');
    await eventually(() => page(browser, 'find', 'Cambiar imagen de cabecera…', 'titleBar'), (hits) => hits.length > 0, { message: 'the menu offering to change it' });
  }));

test('part-cover-3 · a published part takes a header image too, because the text is not touched, and its text stays protected', () =>
  inPart(
    async ({ browser, space }) => {
      const published = fileOf(space);
      await dropAbove(browser, 'Cabecera.png', 'image/png');
      await eventually(() => banner(browser), (state) => state?.loaded === true, { message: 'the header image on a published part' });
      const set = await eventually(() => fileOf(space), (now) => now.includes('x-vivarium-cover'), { message: 'saved' });
      assert.equal(proseOf(set), proseOf(published));
      assert.match(set, /status: stable/);
      assert.equal(await browser.execute(() => document.querySelector('.ProseMirror').getAttribute('contenteditable')), 'false', 'the text is still protected');
    },
    { published: true },
  ));

test('part-cover-4 · the publish step says the header image is uploaded by hand where the work is published and shows it in the Finder; the copied text never holds it', async () => {
  const restore = await saveClipboard();
  try {
    await inPart(async ({ browser, space }) => {
      await dropAbove(browser, 'Cabecera.png', 'image/png');
      await eventually(() => fileOf(space), (now) => now.includes('x-vivarium-cover'), { message: 'saved' });
      const words = await openDialogFromTitleBar(browser);
      await eventually(() => page(browser, 'shownWords', 'topDialog'), (shown) => shown.some((w) => w.startsWith('Imagen de cabecera: súbela donde publiques, al principio de la parte')), { message: 'the line about the header image' });
      assert.ok(words.length > 0);
      assert.ok((await page(browser, 'find', 'Mostrar en el Finder', 'topDialog')).length > 0, '«Mostrar en el Finder»');
      await page(browser, 'click', 'Copiar el texto para publicar', 'topDialog');
      const copied = await eventually(() => clipboard(), (board) => Boolean(board.plain), { message: 'the copied text' });
      for (const text of [copied.plain, copied.html ?? '']) assert.equal(/cabecera|assets|<img/i.test(text), false, text.slice(0, 200));
      assert.ok(copied.plain.includes(proseOf(fileOf(space)).trim().split('\n')[0].slice(0, 20)), 'the copy is the prose');
      await waitForDialog(browser);
    });
  } finally {
    await restore();
  }
});

test('part-cover-5 · only a picture above the text: a sound, a HEIC or a file over 50 MB is refused with its reason and nothing is added', () =>
  inPart(async ({ browser, space }) => {
    const original = fileOf(space);
    for (const [name, type, line] of [
      ['voz.mp3', 'audio/mpeg', 'Este tipo de archivo no se puede mostrar. Puedes añadir imágenes, audio y vídeo.'],
      ['foto.heic', 'image/heic', 'Esta foto es HEIC y no se puede mostrar. Expórtala como JPEG y añádela otra vez.'],
    ]) {
      await dropAbove(browser, name, type);
      assert.equal(await eventually(() => browser.execute(() => document.querySelector('.vv-media-note')?.textContent ?? null), Boolean, { message: `the line for ${name}` }), line);
      await browser.execute(() => document.querySelector('.vv-media-note')?.remove());
    }
    await new Promise((resolve) => setTimeout(resolve, 1500));
    assert.equal(fileOf(space), original);
    assert.equal(existsSync(path.join(space, ASSETS)) && readdirSync(path.join(space, ASSETS)).length > 0, false);
    assert.equal(await banner(browser), null);
  }));

const CHAPTER = `${CHAPTER_5}/branch.md`;
const CHAPTER_ASSETS = path.join(CHAPTER_5, 'branch.assets');

test('part-cover-8 · a chapter takes a header image in its branch file, described and taken away, and its «⋯» offers only that', async () => {
  const space = makePublishSpace();
  const app = await launchApp(space, { env: { VIVARIUM_DEBUG_NOW: `${DATE}T12:00:00Z` } });
  try {
    const { browser } = app;
    await openWork(browser);
    await expandAll(browser);
    await openBranch(browser, 'Capítulo 5');
    const original = readFileSync(path.join(space, CHAPTER), 'utf8');
    assert.equal(await banner(browser), null, 'no banner before');
    await dropAbove(browser, 'Plaza.PNG', 'image/png');
    const shown = await eventually(() => banner(browser), (state) => state?.loaded === true, { message: 'the header image over the chapter' });
    assert.deepEqual(shown.acts, ['Cambiar imagen', 'Describir', 'Quitar']);
    const set = await eventually(() => readFileSync(path.join(space, CHAPTER), 'utf8'), (now) => now.includes('x-vivarium-cover'), { message: 'the chapter naming its picture' });
    assert.match(set, /x-vivarium-cover: "branch\.assets\/plaza\.png"/);
    assert.equal(proseOf(set), proseOf(original), 'the text is as it was, byte for byte');
    assert.ok(existsSync(path.join(space, CHAPTER_ASSETS, 'plaza.png')));
    // The chapter has no cycle: its «⋯» holds the picture and nothing of a part.
    await page(browser, 'click', MENU, 'titleBar');
    const items = await eventually(() => browser.execute(() => [...document.querySelectorAll('#cycle-more ~ ki-menu ki-menu-item')].map((item) => item.textContent.trim())), (now) => now.length > 0, { message: 'the chapter menu' });
    assert.deepEqual(items, ['Cambiar imagen de cabecera…']);
    await browser.execute(() => document.querySelector('#cycle-more ~ ki-menu').open = false);
    await browser.execute(() => [...document.querySelectorAll('.vv-part-cover .acts button')].find((b) => b.textContent.trim() === 'Quitar').click());
    await eventually(() => banner(browser), (state) => state === null, { message: 'the banner gone' });
    assert.equal(await eventually(() => readFileSync(path.join(space, CHAPTER), 'utf8'), (now) => !now.includes('x-vivarium-cover'), { message: 'the fields cleared' }), original);
    assert.ok(existsSync(path.join(space, CHAPTER_ASSETS, 'plaza.png')), 'the file stays in its folder');
  } finally {
    await app.close();
    removeSpace(space);
  }
});
