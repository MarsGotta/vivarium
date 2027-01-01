// gdd:shell-3, shell-4, shell-5, columns-1 — The navigator and the panel are resized by dragging a handle on their inner edge, from the
// keyboard, and by a double click that brings back the drawn width; the widths are kept in the space and come back. The panel
// folds by itself in a document and in a narrow window, and leaves as she had it what she folded herself.
import assert from 'node:assert/strict';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, openBranch, openWork, page } from '../support/ui.mjs';
import { WORK, ZEED } from '../support/work-documents.mjs';

const SETTINGS = '.vivarium/space.json';

const widths = (browser) => browser.execute(() => {
  const width = (selector) => Math.round(document.querySelector(selector).getBoundingClientRect().width);
  return {
    navigator: width('vv-navigator .wrap'),
    panel: width('vv-panel .panel'),
    column: Math.round(document.querySelector('vv-editor-pane .column').getBoundingClientRect().width),
    row: Math.round(document.querySelector('.row').getBoundingClientRect().width),
  };
});

/** Drags the handle of `column` to `x`, in points from the left of the window, with the pointer events a mouse makes. */
const drag = (browser, column, x) => browser.execute((column, x) => {
  const handle = [...document.querySelectorAll('vv-column-handle')][column === 'navigator' ? 0 : 1].querySelector('[role="separator"]');
  const box = handle.getBoundingClientRect();
  const at = { bubbles: true, composed: true, button: 0, pointerId: 1, pointerType: 'mouse', isPrimary: true, clientY: box.top + box.height / 2 };
  handle.dispatchEvent(new PointerEvent('pointerdown', { ...at, clientX: box.left + box.width / 2, buttons: 1 }));
  document.dispatchEvent(new PointerEvent('pointermove', { ...at, clientX: x, buttons: 1 }));
  document.dispatchEvent(new PointerEvent('pointerup', { ...at, clientX: x }));
}, column, x);

const press = (browser, column, key, extra = {}) => browser.execute((column, key, extra) => {
  const handle = [...document.querySelectorAll('vv-column-handle')][column === 'navigator' ? 0 : 1].querySelector('[role="separator"]');
  handle.focus();
  handle.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true, ...extra }));
}, column, key, extra);

const doubleClick = (browser, column) => browser.execute((column) => {
  const handle = [...document.querySelectorAll('vv-column-handle')][column === 'navigator' ? 0 : 1].querySelector('[role="separator"]');
  handle.dispatchEvent(new MouseEvent('dblclick', { bubbles: true, cancelable: true }));
}, column);

const within = (actual, expected, message) => assert.ok(Math.abs(actual - expected) <= 1, `${message}: ${actual}, expected ${expected}`);

async function withWork(run, prepare = () => {}) {
  const space = makeSpace();
  prepare(space);
  const app = await launchApp(space, { appearance: 'light' });
  try {
    await openWork(app.browser);
    await eventually(() => widths(app.browser), (found) => found.navigator > 0, { message: 'the workspace laid out' });
    await run({ browser: app.browser, space });
  } finally {
    await app.close();
    removeSpace(space);
  }
}

test('shell-3 · dragging the handle between the navigator and the editor widens it within its limits, and the text column keeps its measure', () => withWork(async ({ browser }) => {
  const drawn = await widths(browser);
  within(drawn.navigator, 248, 'the navigator has the drawn width to start with');
  within(drawn.panel, 340, 'the panel has the drawn width to start with');
  await drag(browser, 'navigator', 330);
  const wider = await eventually(() => widths(browser), (found) => found.navigator > 300, { message: 'the navigator widened' });
  within(wider.navigator, 330, 'the navigator follows the pointer');
  await drag(browser, 'navigator', 5);
  within((await widths(browser)).navigator, 200, 'and stops at its least width');
  await drag(browser, 'navigator', 330);
  assert.ok((await widths(browser)).column >= 640, 'the text column keeps the 640 points drawn while there is room');
}));

test('columns-1 · the panel has no greatest width of its own: it grows until the text is as narrow as it can still be read, and gives it back when the window narrows', () => withWork(async ({ browser }) => {
  await openBranch(browser, 'Parte (II)');
  await drag(browser, 'panel', 700);
  within((await widths(browser)).panel, 740, 'the panel is wider than the text when the author wants it so');
  await drag(browser, 'panel', 5);
  const widest = await widths(browser);
  within(widest.panel, widest.row - 248 - 450, 'and stops where the text would not be read');
  assert.ok(widest.column >= 380, `the text keeps 380 points: ${widest.column}`);
  await drag(browser, 'navigator', 900);
  within((await widths(browser)).navigator, 248, 'the navigator has nothing left to take');
  await press(browser, 'panel', 'Home');
  await press(browser, 'navigator', 'End');
  const lateral = await widths(browser);
  within(lateral.navigator, lateral.row - 280 - 450, 'with the panel at its least the navigator takes the same room');
  await doubleClick(browser, 'navigator');
  await drag(browser, 'panel', 5);
  await sizeViewport(browser, 1200, 900);
  const narrow = await eventually(() => widths(browser), (found) => found.row === 1200 && found.panel < 600, { message: 'the panel in the narrower window' });
  within(narrow.panel, 1200 - 248 - 450, 'a narrower window takes from the panel, not from the text');
  assert.ok(narrow.column >= 380, `the text can still be read: ${narrow.column}`);
  await sizeViewport(browser, 1440, 900);
  await eventually(() => widths(browser), (found) => Math.abs(found.panel - widest.panel) <= 1, { message: 'and the panel goes back to the width she chose' });
}));

test('shell-4 · the handles work from the keyboard and a double click brings back the drawn width', () => withWork(async ({ browser }) => {
  const label = await browser.execute(() => [...document.querySelectorAll('vv-column-handle [role="separator"]')].map((handle) => [handle.getAttribute('aria-label'), handle.tabIndex, handle.getAttribute('aria-orientation')]));
  assert.deepEqual(label, [['Cambiar el ancho del navegador', 0, 'vertical'], ['Cambiar el ancho del panel', 0, 'vertical']]);
  await press(browser, 'navigator', 'ArrowRight');
  within((await widths(browser)).navigator, 264, 'Right widens the navigator by a step');
  await press(browser, 'navigator', 'ArrowLeft', { shiftKey: true });
  within((await widths(browser)).navigator, 200, 'Shift and Left narrows it by a big step, to its least');
  await press(browser, 'navigator', 'End');
  assert.ok((await widths(browser)).navigator > 300, 'End widens it as far as it goes');
  await press(browser, 'navigator', 'Home');
  within((await widths(browser)).navigator, 200, 'Home takes it to its least');
  await press(browser, 'panel', 'ArrowLeft');
  within((await widths(browser)).panel, 356, 'Left widens the panel by a step: the handle moves toward the editor');
  await doubleClick(browser, 'navigator');
  await doubleClick(browser, 'panel');
  const back = await widths(browser);
  within(back.navigator, 248, 'a double click brings the navigator back');
  within(back.panel, 340, 'and the panel');
}));

test('shell-5 · the widths the author chose are kept in the space and come back when the app is opened again', async () => {
  const space = makeSpace();
  const first = await launchApp(space, { appearance: 'light' });
  try {
    await openWork(first.browser);
    await drag(first.browser, 'navigator', 300);
    await drag(first.browser, 'panel', 1440 - 400);
    await eventually(() => existsSync(path.join(space, SETTINGS)) && readFileSync(path.join(space, SETTINGS), 'utf8'), (text) => text.includes('"layout"') && text.includes('"panel":400'), { message: 'the widths written to the space settings' });
    assert.match(readFileSync(path.join(space, SETTINGS), 'utf8'), /"layout":\{"conversations":true,"navigator":300,"panel":400\}/);
  } finally {
    await first.close();
  }
  const second = await launchApp(space, { appearance: 'light' });
  try {
    await openWork(second.browser);
    const back = await eventually(() => widths(second.browser), (found) => Math.abs(found.navigator - 300) <= 1, { message: 'the navigator at the width the author chose' });
    within(back.navigator, 300, 'the navigator');
    within(back.panel, 400, 'the panel');
    await doubleClick(second.browser, 'navigator');
    await doubleClick(second.browser, 'panel');
    await eventually(() => readFileSync(path.join(space, SETTINGS), 'utf8'), (text) => !text.includes('layout'), { message: 'the drawn widths leave nothing in the settings' });
  } finally {
    await second.close();
    removeSpace(space);
  }
});

const panelShown = (browser) => browser.execute(() => Boolean(document.querySelector('vv-panel .panel')?.checkVisibility()));

const panelIs = (browser, shown, message) => eventually(() => panelShown(browser), (found) => found === shown, { message });

/** The fixture has no document of the tree: the panel folds only in one. */
const addSeed = (space) => writeFileSync(path.join(space, WORK, 'zeed.md'), ZEED);

async function openSeed(browser) {
  await page(browser, 'click', 'Semilla', 'navigator');
  await panelIs(browser, false, 'the document opens with the panel folded');
}

test('panel-fold-1 · a panel she opened and folded again in a document stays folded when she leaves it', () => withWork(async ({ browser }) => {
  await openBranch(browser, 'Parte (II)');
  await openSeed(browser);
  await page(browser, 'click', 'Mostrar el panel (⌥⌘0)', 'titleBar');
  await panelIs(browser, true, 'the panel opened by hand');
  await page(browser, 'click', 'Ocultar el panel (⌥⌘0)', 'titleBar');
  await panelIs(browser, false, 'and folded again');
  await openBranch(browser, 'Parte (II)');
  assert.equal(await panelShown(browser), false, 'the part keeps the panel folded, as she left it');
}, addSeed));

test('panel-fold-2 · leaving a document in a window under 1200 points leaves the panel folded until the window grows', () => withWork(async ({ browser }) => {
  await sizeViewport(browser, 1440, 900);
  await openBranch(browser, 'Parte (II)');
  await openSeed(browser);
  await sizeViewport(browser, 1100, 900);
  await openBranch(browser, 'Parte (II)');
  assert.equal(await panelShown(browser), false, 'there is no room for the panel beside the part');
  await sizeViewport(browser, 1440, 900);
  await panelIs(browser, true, 'the panel comes back with the room');
}, addSeed));
