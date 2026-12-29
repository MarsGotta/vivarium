// gdd:media-16 — Media and the blocks' handles work together: a picture has its handle and can be dragged to another place, «+» opens a
// «/» menu that offers «Imagen» in a root, a drop of Finder files still inserts media while the grip drags a block, and the
// grip's drop line is the block's own, apart from the moss line of a file.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { dragGripTo, handleState, hoverBlock } from '../support/blocks.mjs';
import { pngBase64 } from '../support/media.mjs';
import { NORA, ROOTS, belowHeader, openRoot } from '../support/roots.mjs';
import { makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, openWork, page, waitForLibrary } from '../support/ui.mjs';

const ASSETS = 'tidewater/roots/characters/nora-vance.assets';
const PNG = pngBase64();

const blocks = (browser) =>
  browser.execute(() => [...document.querySelector('.vv-prose').children].filter((el) => el.localName !== 'div' || !el.classList.contains('vv-media-drop')).map((el) => (el.classList.contains('vv-media') ? 'media' : el.textContent.trim().slice(0, 8))));

async function inRoot(run) {
  const space = makeSpace({ additions: [['roots', ROOTS]] });
  mkdirSync(path.join(space, ASSETS), { recursive: true });
  writeFileSync(path.join(space, ASSETS, 'ventana.png'), Buffer.from(PNG, 'base64'));
  const file = path.join(space, NORA);
  writeFileSync(file, `${readFileSync(file, 'utf8').trimEnd()}\n\nPrimero.\n\n![Nora en la ventana](nora-vance.assets/ventana.png)\n\nSegundo.\n`);
  const app = await launchApp(space);
  try {
    const { browser } = app;
    await waitForLibrary(browser);
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (hits) => hits.length > 0, { message: 'the root in the navigator' });
    await openRoot(browser, 'Nora Vance');
    await eventually(() => blocks(browser), (shown) => shown.includes('media') && shown.includes('Segundo.'), { message: 'the root with its picture' });
    return await run({ browser, space, file });
  } finally {
    await app.close();
    removeSpace(space);
  }
}

const mediaAt = async (browser) => (await blocks(browser)).indexOf('media');

test('media-16 · a picture has the blocks\' handle, and dragging its grip moves it with the file following byte for byte', () =>
  inRoot(async ({ browser, file }) => {
    const before = readFileSync(file, 'utf8');
    const at = await mediaAt(browser);
    await hoverBlock(browser, at, 20);
    const shown = await eventually(() => handleState(browser), (state) => state?.shown === true, { message: 'the handle on the picture' });
    assert.equal(shown.mode === 'locked', false);
    // While the grip is held, the block's own line shows where it will land, and the moss line of a file does not.
    const first = await browser.execute(() => document.querySelector('.vv-prose').children[1].getBoundingClientRect().top + 4);
    await dragGripTo(browser, first, { release: false });
    assert.equal(await browser.execute(() => Boolean(document.querySelector('.vv-block-drop:not([hidden])'))), true, 'the line of the drag');
    assert.equal(await browser.execute(() => Boolean(document.querySelector('.vv-media-drop'))), false, 'not the line of a file');
    await browser.execute(() => {
      const init = { bubbles: true, composed: true, button: 0, pointerId: 1, pointerType: 'mouse', isPrimary: true, buttons: 0 };
      window.dispatchEvent(new PointerEvent('pointerup', init));
    });
    const moved = await eventually(() => blocks(browser), (now) => now.indexOf('media') < at, { message: 'the picture moved up' });
    assert.ok(moved.indexOf('media') < at);
    const saved = await eventually(() => readFileSync(file, 'utf8'), (now) => now !== before, { timeout: 12_000, message: 'the root saved' });
    // The header is turned into the new format by the first change; the blocks are the text below it.
    const lines = belowHeader(saved).split('\n\n');
    assert.deepEqual([...lines].sort(), belowHeader(before).split('\n\n').sort(), 'the same blocks, byte for byte, in another order');
    assert.ok(lines.indexOf('![Nora en la ventana](nora-vance.assets/ventana.png)') < belowHeader(before).split('\n\n').indexOf('![Nora en la ventana](nora-vance.assets/ventana.png)'));
  }));

test('media-16 · «+» opens the «/» menu with «Imagen» in a root, and files dropped from Finder still arrive as blocks', () =>
  inRoot(async ({ browser, space, file }) => {
    await hoverBlock(browser, 1);
    await browser.execute(() => document.querySelector('.vv-handle-add').click());
    const options = await eventually(
      () => browser.execute(() => [...document.querySelectorAll('.slash-menu [role="option"]')].map((o) => o.textContent.trim())),
      (rows) => rows.length > 0,
      { message: 'the «/» menu' },
    );
    assert.ok(options.includes('Imagen'), options.join(' | '));
    await browser.keys('Escape');
    await browser.execute(() => document.execCommand('delete'));
    const count = (await blocks(browser)).filter((block) => block === 'media').length;
    await browser.execute((png) => {
      const transfer = new DataTransfer();
      transfer.items.add(new File([Uint8Array.from(atob(png), (c) => c.charCodeAt(0))], 'Faro.png', { type: 'image/png' }));
      const prose = document.querySelector('.ProseMirror');
      const box = prose.children[1].getBoundingClientRect();
      const init = { bubbles: true, cancelable: true, dataTransfer: transfer, clientX: box.left + 20, clientY: box.bottom - 1 };
      prose.dispatchEvent(new DragEvent('dragover', init));
      prose.dispatchEvent(new DragEvent('drop', init));
    }, PNG);
    await eventually(() => blocks(browser), (now) => now.filter((block) => block === 'media').length === count + 1, { message: 'the dropped file as a block' });
    const saved = await eventually(() => text(space, NORA), (now) => now.includes('faro.png'), { timeout: 12_000, message: 'the root saved' });
    assert.match(saved, /\[\]\(nora-vance\.assets\/faro\.png\)|!\[\]\(nora-vance\.assets\/faro\.png\)/);
    assert.ok(existsSync(path.join(path.dirname(file), 'nora-vance.assets/faro.png')));
    await sleep(300);
  }));
