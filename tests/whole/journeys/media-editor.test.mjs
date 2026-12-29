// gdd:media-5 media-6 media-7 media-8 media-9 media-10 media-11 media-12 media-13
// Round 6, media (core): what the author does with pictures, sounds and films in a document and in a root: they show where their line
// is, their description is the alt text, files dropped, pasted or chosen arrive as blocks, a click opens the viewer, a refused file says
// why, and a part of the novel takes none.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { pngBase64, silence } from '../support/media.mjs';
import { NORA, ROOTS, belowHeader, openRoot } from '../support/roots.mjs';
import { makeSpace, removeSpace, snapshot, text } from '../support/space.mjs';
import { PART_2 } from '../support/paths.mjs';
import { spaceWith } from '../support/work-documents.mjs';
import { eventually, openBranch, openWork, page, type, waitForLibrary } from '../support/ui.mjs';
import { showText } from '../support/document-views.mjs';

const ASSETS = 'tidewater/roots/characters/nora-vance.assets';
const PNG = pngBase64();

/** A root with a paragraph, a picture, a sound and a link to a file that is not there, as the author's own Markdown holds them. */
function rootWithMedia(space) {
  mkdirSync(path.join(space, ASSETS), { recursive: true });
  writeFileSync(path.join(space, ASSETS, 'ventana.png'), Buffer.from(PNG, 'base64'));
  writeFileSync(path.join(space, ASSETS, 'voz.wav'), silence());
  const file = path.join(space, NORA);
  const source = readFileSync(file, 'utf8').trimEnd();
  const body = [
    '![Nora en la ventana, kasa](nora-vance.assets/ventana.png)',
    '[Cómo suena cuando miente](nora-vance.assets/voz.wav)',
    '![El faro](nora-vance.assets/falta.jpg)',
    'Un párrafo para soltar encima.',
  ].join('\n\n');
  writeFileSync(file, `${source}\n\n${body}\n`);
}

/** What Finder does with files dragged over the text, and dropped or pasted on it (a drop event carrying the files). */
const bring = (browser, how, files, block = 0) =>
  browser.execute(
    (how, files, block) => {
      const transfer = new DataTransfer();
      for (const [name, type, base64] of files) {
        transfer.items.add(new File([Uint8Array.from(atob(base64), (c) => c.charCodeAt(0))], name, { type }));
      }
      const prose = document.querySelector('.ProseMirror');
      if (how === 'paste') {
        const event = new Event('paste', { bubbles: true, cancelable: true });
        Object.defineProperty(event, 'clipboardData', { value: transfer });
        prose.focus();
        prose.dispatchEvent(event);
        return;
      }
      const blocks = [...prose.children].filter((child) => child.getBoundingClientRect().height > 0);
      const box = blocks[block].getBoundingClientRect();
      const init = { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: box.left + 20, clientY: box.bottom - 1 };
      prose.dispatchEvent(new DragEvent('dragover', init));
      if (how === 'drop') prose.dispatchEvent(new DragEvent('drop', init));
    },
    how,
    files,
    block,
  );

const mediaBlocks = (browser) =>
  browser.execute(() =>
    [...document.querySelectorAll('.vv-media')].map((figure) => ({
      kind: figure.dataset.kind,
      caption: figure.querySelector('.vv-media-caption').value,
      missing: Boolean(figure.querySelector('.vv-media-missing')),
      loaded: figure.querySelector('img') ? figure.querySelector('img').complete && figure.querySelector('img').naturalWidth > 0 : null,
    })),
  );

/**
 * What the Escape key does to an open modal dialog. The keys of the WebDriver are events made by the page, and since macOS 27.3 WebKit
 * closes a dialog only with a key the author presses: this asks the dialog to close the way that key does, with its own `cancel` event.
 */
const escapeDialog = (browser, selector) =>
  browser.execute((selector) => document.querySelector(selector).shadowRoot.querySelector('dialog').requestClose(), selector);

const note = (browser) => browser.execute(() => document.querySelector('.vv-media-note')?.textContent ?? null);

test('media-5 media-6 media-10 media-13 · a root shows its picture, sound and missing file; the description is the alt text; a click opens the viewer', async () => {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  rootWithMedia(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (hits) => hits.length > 0, { message: 'the root in the navigator' });
    await openRoot(browser, 'Nora Vance');
    const shown = await eventually(() => mediaBlocks(browser), (blocks) => blocks.length === 3 && blocks[2].missing, { message: 'the three media blocks' });
    assert.deepEqual(
      shown.map(({ kind, caption, missing }) => ({ kind, caption, missing })),
      [
        { kind: 'image', caption: 'Nora en la ventana, kasa', missing: false },
        { kind: 'audio', caption: 'Cómo suena cuando miente', missing: false },
        { kind: 'image', caption: 'El faro', missing: true },
      ],
    );
    await eventually(() => mediaBlocks(browser), (blocks) => blocks[0].loaded === true, { message: 'the picture loading' });
    const missingName = await browser.execute(() => document.querySelector('.vv-media-missing span').textContent);
    assert.equal(missingName, 'falta.jpg');
    // The alt text of a picture is not prose: no spelling mark under it, and the words in it are not read as the text of the root.
    const marks = await browser.execute(() => document.querySelectorAll('.vv-media .vv-spell, .vv-media [class*="spell"]').length);
    assert.equal(marks, 0);

    // Editing the description changes the alt text of that line and nothing else.
    const before = text(space, NORA);
    await browser.execute(() => {
      const input = document.querySelector('.vv-media-caption');
      input.focus();
      input.value = 'Nora en la ventana';
      input.dispatchEvent(new Event('input', { bubbles: true }));
    });
    const saved = await eventually(() => text(space, NORA), (now) => now !== before, { timeout: 10_000, message: 'the root saved with its new description' });
    // The first change of a root also turns its header into the new format; the text keeps every other byte.
    assert.equal(belowHeader(saved), belowHeader(before).replace('![Nora en la ventana, kasa](', '![Nora en la ventana]('));
    assert.match(saved, /^x-vivarium-properties:\n  - name: Papel\n    holds: text\n    values:\n      - value: Vigila el puerto$/m);

    // A click on the picture opens it in a viewer, and Escape closes it.
    await browser.execute(() => document.querySelector('.vv-media-open').click());
    await eventually(() => browser.execute(() => Boolean(document.querySelector('.vv-media-viewer-image'))), Boolean, { message: 'the viewer opening' });
    assert.equal(await browser.execute(() => document.querySelector('ki-dialog.vv-media-viewer').getAttribute('heading')), 'Nora en la ventana');
    await escapeDialog(browser, '.vv-media-viewer');
    await eventually(() => browser.execute(() => Boolean(document.querySelector('.vv-media-viewer'))), (open) => !open, { message: 'the viewer closing with Escape' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('media-7 media-8 media-11 · files dropped or pasted arrive as one block each, at the line they were dropped on; a refused file says why', async () => {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  rootWithMedia(space);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (hits) => hits.length > 0, { message: 'the root in the navigator' });
    await openRoot(browser, 'Nora Vance');
    await eventually(() => mediaBlocks(browser), (blocks) => blocks.length === 3, { message: 'the media blocks' });

    // Dragging a file over the text shows where it will land, a moss line between two blocks; nothing is written yet.
    const before = snapshot(space);
    await bring(browser, 'over', [['a.png', 'image/png', PNG]], 0);
    await eventually(() => browser.execute(() => Boolean(document.querySelector('.vv-media-drop'))), Boolean, { message: 'the line of the drop' });
    assert.deepEqual(snapshot(space), before);

    // Two files dropped at once: one block each, in order, copied beside the root under safe names.
    await bring(browser, 'drop', [['Ventana de Nora (2).PNG', 'image/png', PNG], ['Su voz.wav', 'audio/wav', silence().toString('base64')]], 0);
    await eventually(() => mediaBlocks(browser), (blocks) => blocks.length === 5, { message: 'one block for each file dropped' });
    const source = await eventually(() => text(space, NORA), (now) => now.includes('ventana-de-nora-2.png'), { timeout: 10_000, message: 'the root saved with the dropped files' });
    assert.match(source, /!\[\]\(nora-vance\.assets\/ventana-de-nora-2\.png\)\n\n\[\]\(nora-vance\.assets\/su-voz\.wav\)/);
    assert.ok(existsSync(path.join(space, ASSETS, 'ventana-de-nora-2.png')));
    assert.ok(existsSync(path.join(space, ASSETS, 'su-voz.wav')));
    assert.equal(await browser.execute(() => Boolean(document.querySelector('.vv-media-drop'))), false, 'the line of the drop stayed');

    // A picture pasted from the clipboard comes in the same way, under a name of its own.
    await bring(browser, 'paste', [['', 'image/png', PNG]]);
    await eventually(() => mediaBlocks(browser), (blocks) => blocks.length === 6, { message: 'the pasted picture' });
    assert.ok(existsSync(path.join(space, ASSETS, 'imagen.png')));

    // A file that is not shown is refused with its reason, and nothing is added.
    const folder = snapshot(space);
    await bring(browser, 'drop', [['nota.pdf', 'application/pdf', PNG]], 0);
    const said = await eventually(() => note(browser), Boolean, { message: 'the line that says why' });
    assert.equal(said, 'Este tipo de archivo no se puede mostrar. Puedes añadir imágenes, audio y vídeo.');
    await bring(browser, 'drop', [['foto.heic', 'image/heic', PNG]], 0);
    await eventually(() => note(browser), (line) => line?.startsWith('Esta foto es HEIC'), { message: 'the line about HEIC' });
    assert.ok((await browser.execute(() => document.querySelector('.vv-media-note').getBoundingClientRect().height)) <= 42, 'the line about HEIC fits one line, with no word alone on a second');
    await sleep(2500);
    assert.deepEqual(Object.keys(snapshot(space)).filter((name) => name.includes('nota.pdf') || name.includes('foto')), []);
    assert.equal((await mediaBlocks(browser)).length, 6);
    assert.ok(Object.keys(folder).length > 0);
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('media-9 · «/» «Imagen» in a document waits for its picture, «Elegir archivo» opens the file picker and puts what is chosen where the caret is', async () => {
  const space = spaceWith(['tone.md']);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await page(browser, 'click', 'Tono', 'navigator');
    // P19: the Tono opens in its Vista; this check works in its text, which «Texto» shows.
    await showText(browser);
    await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.text?.includes('Frases cortas'), { message: 'Tono open' });
    // The window is told, as the system's panel would be, what the author chose.
    await browser.execute(() => {
      window.__picker = null;
      HTMLInputElement.prototype.click = function click() {
        if (this.type === 'file') window.__picker = this;
      };
    });
    await page(browser, 'caret', -1, 'end');
    await browser.keys(['Enter']);
    await type(browser, '/Imagen');
    const items = await eventually(() => browser.execute(() => [...document.querySelectorAll('.slash-menu [role=option]')].map((row) => row.textContent.trim())), (rows) => rows.length > 0, { message: 'the «/» menu' });
    assert.deepEqual(items, ['Imagen']);
    await browser.keys(['Enter']);
    // InsertarBloques «Imagen: vacía y puesta»: the place waits for its picture, and says how to bring it.
    await eventually(() => browser.execute(() => document.querySelector('.vv-media-waiting')?.innerText.replace(/\s+/g, ' ')), (words) => words?.includes('Arrastra una imagen'), { message: 'the place of the picture' });
    await browser.execute(() => document.querySelector('.vv-media-waiting ki-button').click());
    await eventually(() => browser.execute(() => Boolean(window.__picker)), Boolean, { message: 'the file picker opening' });
    assert.equal(await browser.execute(() => window.__picker.multiple), true);
    await browser.execute((png) => {
      const transfer = new DataTransfer();
      transfer.items.add(new File([Uint8Array.from(atob(png), (c) => c.charCodeAt(0))], 'mapa del puerto.png', { type: 'image/png' }));
      Object.defineProperty(window.__picker, 'files', { value: transfer.files });
      window.__picker.dispatchEvent(new Event('change'));
    }, PNG);
    await eventually(() => mediaBlocks(browser), (blocks) => blocks.length === 1, { message: 'the chosen picture' });
    const saved = await eventually(() => text(space, 'tidewater/tone.md'), (now) => now.includes('tone.assets'), { timeout: 10_000, message: 'Tono saved with its picture' });
    assert.match(saved, /Frases cortas\. Nada de adverbios en -mente\.\n\n!\[\]\(tone\.assets\/mapa-del-puerto\.png\)\n/);
    assert.ok(existsSync(path.join(space, 'tidewater/tone.assets/mapa-del-puerto.png')));
    assert.equal(saved.includes('/Imagen'), false, 'what was typed after the slash stayed in the text');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('media-12 · a part takes media since 24 December (P20): it stands in a card that says it is not published, and the file holds it', async () => {
  const space = makeSpace();
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    await openWork(browser);
    await openBranch(browser, 'Parte (II)');
    await bring(browser, 'drop', [['a.png', 'image/png', PNG]], 0);
    await eventually(() => mediaBlocks(browser), (blocks) => blocks.length === 1, { message: 'the picture in the part' });
    assert.equal(await browser.execute(() => document.querySelector('.vv-prose .vv-work[data-of="mediaBlock"]')?.dataset.work), 'No sale al publicar');
    const saved = await eventually(() => text(space, PART_2), (now) => now.includes('part-2.assets'), { timeout: 10_000, message: 'the part saved with its picture' });
    assert.match(saved, /\n\n!\[\]\(part-2\.assets\/a\.png\)\n\n/);
    assert.ok(existsSync(path.join(space, 'tidewater/branches/ep3-harvest-festival/ch-05-iris/part-2.assets/a.png')));
  } finally {
    await app.close();
    removeSpace(space);
  }
});
