// A file that is still being copied in lands where the author meant, in the document it started in, and once. Found by the bug review of round 7.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { pngBase64 } from '../support/media.mjs';
import { PART_2 } from '../support/paths.mjs';
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { makeSpace, removeSpace, text } from '../support/space.mjs';
import { NORA, ROOTS, openRoot } from '../support/roots.mjs';
import { spaceWith } from '../support/work-documents.mjs';
import { eventually, openBranch, openWork, page, waitForLibrary } from '../support/ui.mjs';
import { showText } from '../support/document-views.mjs';

const PNG = pngBase64();

async function openTone(browser) {
  await waitForLibrary(browser);
  await openWork(browser);
  await page(browser, 'click', 'Raíces', 'navigator');
  await page(browser, 'click', 'Tono', 'navigator');
  // P19: the Tono opens in its Vista; this check works in its text, which «Texto» shows.
  await showText(browser);
  await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.text?.includes('Frases cortas'), { message: 'Tono open' });
}

const proseBlocks = (browser) =>
  browser.execute(() => [...document.querySelector('.vv-prose').children].map((el) => `${el.localName}:${el.textContent.trim()}`));


test('race-1 · what is typed on the line while a pasted picture is copied in stays whole', async () => {
  const space = spaceWith(['tone.md']);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openTone(browser);
    await page(browser, 'caret', -1, 'end');
    await browser.keys(['Enter']);
    await sleep(300);
    await browser.execute((png) => {
      const prose = document.querySelector('.ProseMirror');
      const transfer = new DataTransfer();
      transfer.items.add(new File([Uint8Array.from(atob(png), (c) => c.charCodeAt(0))], '', { type: 'image/png' }));
      const event = new Event('paste', { bubbles: true, cancelable: true });
      Object.defineProperty(event, 'clipboardData', { value: transfer });
      prose.focus();
      prose.dispatchEvent(event);
      prose.editor.commands.insertContent('Hola mundo');
    }, PNG);
    await eventually(() => browser.execute(() => document.querySelectorAll('.vv-media').length), (n) => n === 1, { message: 'the pasted picture' });
    await sleep(2500);
    const blocks = await proseBlocks(browser);
    assert.ok(blocks.includes('p:Hola mundo'), `the typed words are whole: ${JSON.stringify(blocks)}`);
    assert.ok(text(space, 'tidewater/tone.md').includes('Hola mundo'), 'the words are saved whole');
    assert.ok(!text(space, 'tidewater/tone.md').includes('\nola mundo'), 'the first letter is not lost');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('race-2 · typing above a drop line while the file is copied in does not split the paragraph', async () => {
  const space = spaceWith(['tone.md']);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openTone(browser);
    await page(browser, 'caret', 0, 'end');
    await sleep(200);
    await browser.execute((png) => {
      const prose = document.querySelector('.ProseMirror');
      const transfer = new DataTransfer();
      transfer.items.add(new File([Uint8Array.from(atob(png), (c) => c.charCodeAt(0))], 'mapa.png', { type: 'image/png' }));
      const block = [...prose.children].filter((child) => child.getBoundingClientRect().height > 0)[0];
      const box = block.getBoundingClientRect();
      const init = { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: box.left + 20, clientY: box.bottom - 1 };
      prose.dispatchEvent(new DragEvent('dragover', init));
      prose.dispatchEvent(new DragEvent('drop', init));
      prose.editor.chain().insertContentAt(1, 'Nota: ').run();
    }, PNG);
    await eventually(() => browser.execute(() => document.querySelectorAll('.vv-media').length), (n) => n === 1, { message: 'the dropped picture' });
    await sleep(2500);
    const blocks = await proseBlocks(browser);
    assert.ok(blocks[0].startsWith('p:Nota: Frases cortas') && blocks[0].endsWith('-mente.'), `the paragraph is whole: ${JSON.stringify(blocks)}`);
    assert.ok(blocks[1]?.startsWith('figure'), `the picture follows it: ${JSON.stringify(blocks)}`);
    assert.ok(!text(space, 'tidewater/tone.md').includes('-m\n\n!['), 'no word is cut in two on disk');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('race-3 · opening a part while a file is still being copied does not put the file in the part', async () => {
  const space = spaceWith(['tone.md']);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await openTone(browser);
    const partBefore = text(space, PART_2);
    await browser.execute((png) => {
      const prose = document.querySelector('.ProseMirror');
      const bytes = Uint8Array.from(atob(png), (c) => c.charCodeAt(0));
      const first = new File([bytes], 'uno.png', { type: 'image/png' });
      const second = new File([bytes], 'dos.png', { type: 'image/png' });
      const read = second.arrayBuffer.bind(second);
      second.arrayBuffer = () => new Promise((resolve) => setTimeout(() => resolve(read()), 3500));
      const transfer = new DataTransfer();
      transfer.items.add(first);
      transfer.items.add(second);
      const fake = { files: [first, second], types: ['Files'], items: transfer.items, getData: () => '', dropEffect: 'copy', effectAllowed: 'all' };
      const block = [...prose.children].filter((child) => child.getBoundingClientRect().height > 0)[0];
      const box = block.getBoundingClientRect();
      const init = { bubbles: true, cancelable: true, clientX: box.left + 20, clientY: box.bottom - 1 };
      for (const type of ['dragover', 'drop']) {
        const event = new DragEvent(type, init);
        Object.defineProperty(event, 'dataTransfer', { value: fake });
        prose.dispatchEvent(event);
      }
    }, PNG);
    await sleep(300);
    await page(browser, 'click', 'Ramas', 'navigator');
    await openBranch(browser, 'Parte (II)');
    await sleep(5000);
    assert.equal(await browser.execute(() => document.querySelectorAll('.vv-media').length), 0, 'no picture in the part');
    assert.equal(text(space, PART_2), partBefore, 'the part is as it was');
    const status = await browser.execute(() => document.querySelector('vv-status-bar')?.textContent?.replace(/\s+/g, ' ').trim() ?? '');
    assert.ok(!status.includes('Sin guardar'), `the part can save: ${status}`);
    await page(browser, 'click', 'Raíces', 'navigator');
    await sleep(300);
    await page(browser, 'click', 'Tono', 'navigator');
    // P19: the Tono opens in its Vista; this check works in its text, which «Texto» shows.
    await showText(browser);
    await eventually(() => page(browser, 'editor'), (editor) => editor.text?.includes('Frases cortas'), { message: 'Tono opens again' });
  } finally {
    await app.close();
    removeSpace(space);
  }
});

test('race-4 · a picture dropped on a root\'s text is brought in once', async () => {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  const ASSETS = 'tidewater/roots/characters/nora-vance.assets';
  mkdirSync(path.join(space, ASSETS), { recursive: true });
  const file = path.join(space, NORA);
  writeFileSync(file, `${readFileSync(file, 'utf8').trimEnd()}\n\nUn párrafo para soltar encima.\n`);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (hits) => hits.length > 0, { message: 'the root in the navigator' });
    await openRoot(browser, 'Nora Vance');
    await sleep(800);
    await browser.execute((png) => {
      const prose = document.querySelector('.ProseMirror');
      const transfer = new DataTransfer();
      transfer.items.add(new File([Uint8Array.from(atob(png), (c) => c.charCodeAt(0))], 'ventana.png', { type: 'image/png' }));
      const blocks = [...prose.children].filter((child) => child.getBoundingClientRect().height > 0);
      const box = blocks[blocks.length - 1].getBoundingClientRect();
      const init = { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: box.left + 20, clientY: box.bottom - 1 };
      prose.dispatchEvent(new DragEvent('dragover', init));
      prose.dispatchEvent(new DragEvent('drop', init));
    }, PNG);
    await sleep(4000);
    assert.deepEqual(readdirSync(path.join(space, ASSETS)), ['ventana.png'], 'one copy of the file');
    assert.equal(await browser.execute(() => document.querySelectorAll('.ProseMirror .vv-media').length), 1);
    assert.ok(!readFileSync(file, 'utf8').includes('x-vivarium-media'), 'the gallery got nothing');
  } finally {
    await app.close();
    removeSpace(space);
  }
});
