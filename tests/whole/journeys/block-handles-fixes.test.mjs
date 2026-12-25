// gdd:block-handles-13 … block-handles-19 (@assumed, from the bug review of 18 December): the grip's menu opens once on a real click and
// acts on the block whose grip opened it, from the pointer or the keyboard and across a document switch; Esc selects a block only when
// nothing else used it; Cmd+D copies and Ctrl+D does not, and the first scene's marker is never copied; «Convertir en» on a whole list
// converts every item.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { BLOCKS_PART, MORE_PART, blocksOf, ACTIONS, chooseEntry, hoverBlock, menuLabels, menuOpen, openMenu, openMenuByKey, order, press } from '../support/blocks.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, openBranch, page } from '../support/ui.mjs';

async function start(t, additions = BLOCKS_PART, count = 7) {
  const space = makeSpace({ additions });
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  await openPart(app.browser);
  await eventually(() => order(app.browser), (blocks) => blocks.length === count, { message: 'the part shows its blocks' });
  return { space, browser: app.browser };
}

test('block-handles-13 · a real click on the grip opens the menu once and it stays open', async (t) => {
  const { browser } = await start(t);
  await hoverBlock(browser, 1);
  await openMenu(browser);
  assert.equal(await menuOpen(browser), true, 'pointerdown, pointerup and the click that follows leave the menu open');
  assert.deepEqual((await menuLabels(browser)).slice(-4), ACTIONS);
});

test('block-handles-14 · the menu opened from the keyboard acts on the block whose grip opened it, not on one of an earlier menu', async (t) => {
  const { browser } = await start(t);
  await hoverBlock(browser, 1);
  await openMenu(browser);
  await browser.keys(['Escape']);
  await sleep(400);
  assert.equal(await menuOpen(browser), false, 'Esc closes the first menu');
  await hoverBlock(browser, 4);
  await openMenuByKey(browser);
  assert.equal(await menuOpen(browser), true, 'Enter on the focused grip opens the menu');
  assert.equal(await browser.execute(() => [...document.querySelectorAll('.vv-prose .vv-block-acting')].map((el) => el.textContent.trim().slice(0, 6)).join()), 'Cuatro', 'the block the menu acts on is washed');
  await chooseEntry(browser, 'Eliminar');
  assert.deepEqual(await order(browser), ['Uno', 'Dos', 'Tres', 'Escena 2', '<!-- nota su', 'Cinco'], '«Cuatro» is gone and «Dos» is still there');
});

test('block-handles-15 · Esc that leaves focus mode does not select a block, so Backspace takes away one character and no block', async (t) => {
  const { space, browser } = await start(t);
  const original = text(space, PART_2);
  await page(browser, 'click', 'Modo foco');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('.workspace.focus-mode'))), Boolean, { message: 'focus mode' });
  await page(browser, 'caret', 1, 'end');
  await sleep(200);
  await browser.keys(['Escape']);
  await sleep(400);
  assert.deepEqual(await browser.execute(() => [Boolean(document.querySelector('.workspace.focus-mode')), document.querySelectorAll('.vv-prose .vv-block-selected').length]), [false, 0], 'focus mode is left and nothing is selected');
  await browser.keys(['Backspace']);
  await sleep(2500);
  assert.equal((await order(browser)).length, 7, 'no block was taken away');
  assert.equal(text(space, PART_2), original);
  // With nothing else to close, Esc still selects the block.
  await page(browser, 'caret', 1, 'end');
  await press(browser, 'Escape');
  assert.equal((await blocksOf(browser)).filter((b) => b.selected).length, 1);
});

test('block-handles-16 · Cmd+A then Cmd+D never copies the marker of the first scene', async (t) => {
  const { space, browser } = await start(t, [['space-additions/part-2-two-scenes.md', PART_2]], 4);
  const markers = () => (text(space, PART_2).match(/<!-- scene:/g) ?? []).length;
  const before = markers();
  await page(browser, 'caret', 1, 'end');
  await browser.keys(['Meta', 'a']);
  await press(browser, 'd', ['meta']);
  await sleep(2500);
  assert.equal(markers(), before, 'the part holds no second marker');
});

test('block-handles-17 · Ctrl+D keeps its place as the Mac\'s delete of the next character and copies nothing; Cmd+D copies', async (t) => {
  const { browser } = await start(t);
  await page(browser, 'caret', 1, 'beforeLast');
  await browser.execute(() => {
    const prose = document.querySelector('.vv-prose');
    prose.focus();
    prose.dispatchEvent(new KeyboardEvent('keydown', { key: 'd', ctrlKey: true, bubbles: true, cancelable: true }));
  });
  await sleep(2500);
  assert.equal((await order(browser)).length, 7, 'Ctrl+D copied no block');
  assert.deepEqual((await order(browser)).slice(0, 3), ['Uno', 'Dos', 'Tres'], 'and the paragraph was not copied');
  await press(browser, 'd', ['meta']);
  assert.equal((await order(browser)).length, 8, 'Cmd+D copies the block');
});

test('block-handles-18 · «Convertir en» on a whole list turns every item', async (t) => {
  const { browser } = await start(t, MORE_PART, 9);
  await page(browser, 'caret', 2, 'end');
  await press(browser, 'Escape');
  assert.equal((await blocksOf(browser))[2].selected, true, 'the list is selected whole');
  await hoverBlock(browser, 2);
  await openMenu(browser);
  assert.ok((await menuLabels(browser)).includes('Convertir en'), 'the list offers «Convertir en»');
  await chooseEntry(browser, 'Convertir en');
  await chooseEntry(browser, 'Texto');
  assert.deepEqual((await blocksOf(browser)).slice(2, 5).map((b) => b.tag), ['p', 'p', 'p'], 'each item is a paragraph of its own');
});

test('block-handles-19 · the open menu is closed and forgets its blocks when another part is opened', async (t) => {
  const { browser } = await start(t);
  await hoverBlock(browser, 2);
  await openMenu(browser);
  assert.equal(await menuOpen(browser), true);
  await openBranch(browser, 'Parte (I)');
  await sleep(800);
  assert.equal(await menuOpen(browser), false, 'the menu is shut by the switch');
  // Whatever the menu says now acts on nothing: a click on an entry the old menu still held changes no block.
  const before = await order(browser);
  await browser.execute(() => {
    const item = [...document.querySelectorAll('.vv-blocks-host ki-menu-item')].find((i) => i.textContent.trim() === 'Eliminar');
    item?.dispatchEvent(new CustomEvent('ki-select', { bubbles: true, composed: true, detail: { value: 'remove' } }));
    document.querySelector('.vv-blocks-host ki-menu').dispatchEvent(new CustomEvent('ki-select', { detail: { value: 'remove' } }));
  });
  await sleep(500);
  assert.deepEqual(await order(browser), before, 'nothing was taken away from the part now open');
});
