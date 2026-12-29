// gdd:scene-undo-1 … scene-undo-5 (@assumed, owner decision of 2026-12-12): a scene can be undone, redone and removed.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

/**
 * A scene started where the author starts it since 16 December (MenusEscribir): the «/» menu's «Cambio de escena», in a new
 * line under the paragraph where the cursor is (the «⋯» of the bar no longer offers it).
 */
async function newScene(browser) {
  await browser.keys('Enter');
  await page(browser, 'insert', '/');
  await eventually(() => page(browser, 'find', 'Cambio de escena', null), (hits) => hits.length > 0, { message: 'the entry «Cambio de escena» of the «/» menu' });
  await page(browser, 'click', 'Cambio de escena', null);
}

const ONE = 'El muelle olía a sal y a gasóleo frío de la noche.';
const TWO = 'Cuando la campana dio las diez, Iris se volvió por fin.';
const TWO_SCENES = [['space-additions/part-2-two-scenes.md', PART_2]];

const scenes = (browser) => browser.execute(() => document.querySelectorAll('.vv-prose .vv-scene').length);
const markers = (space) => (text(space, PART_2).match(/<!-- scene:/g) ?? []).length;

async function start(t, additions = []) {
  const space = makeSpace({ additions });
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  await openPart(app.browser);
  return { space, browser: app.browser };
}

test('scene-undo-1 · Cmd+Z takes back a scene the button started, Cmd+Shift+Z puts it back, and the file follows', async (t) => {
  const { space, browser } = await start(t);
  await page(browser, 'caret', 0, 'end');
  await newScene(browser);
  await eventually(() => text(space, PART_2), (source) => source.includes('* * *'), { timeout: 12_000, message: 'a break in the file' });
  await sleep(500);
  await browser.keys(['Meta', 'z']);
  await eventually(() => text(space, PART_2), (source) => !source.includes('* * *'), { timeout: 12_000, message: 'the scene is gone from the file' });
  await eventually(() => scenes(browser), (count) => count <= 1);
  await sleep(1500);
  await browser.keys(['Meta', 'Shift', 'z']);
  await eventually(() => text(space, PART_2), (source) => source.includes('* * *'), { timeout: 12_000, message: 'the scene is back in the file' });
});

test('scene-undo-2 · the scene button does nothing when a break already follows the paragraph, and shows no notice', async (t) => {
  const { space, browser } = await start(t);
  await page(browser, 'caret', 0, 'end');
  await newScene(browser);
  await eventually(() => markers(space), (count) => count === 2, { timeout: 12_000 });
  await sleep(500);
  const before = text(space, PART_2);
  // The first block is now the marker of the first scene, and the paragraph is the second.
  await page(browser, 'caret', 1, 'end');
  await newScene(browser);
  await sleep(1500);
  assert.equal(text(space, PART_2), before, 'a second break was not written');
  assert.equal(await page(browser, 'find', 'Pon el cursor en un párrafo para empezar una escena.').then((hits) => hits.length), 0, 'no notice is shown');
});

test('scene-undo-3 · Backspace at the start of the paragraph after a break removes it; the first scene keeps its data, and the second one\'s moves to it when it had none', async (t) => {
  const { space, browser } = await start(t, TWO_SCENES);
  const index = await page(browser, 'caretInBlock', TWO, 'end');
  await page(browser, 'caretAfterText', index, 0);
  await sleep(100);
  await browser.keys('Backspace');
  const now = await eventually(() => text(space, PART_2), (source) => !source.includes('* * *'), { timeout: 12_000, message: 'the break is gone' });
  assert.ok(now.includes('<!-- scene: aaa111\nplace: El muelle\n-->') && !now.includes('bbb222'), now);
  assert.ok(now.includes(ONE) && now.includes(TWO));
});

test('scene-undo-4 · Delete at the end of the paragraph before a break removes it', async (t) => {
  const { space, browser } = await start(t, TWO_SCENES);
  await page(browser, 'caretInBlock', ONE, 'end');
  await sleep(100);
  await browser.keys('Delete');
  const now = await eventually(() => text(space, PART_2), (source) => !source.includes('* * *'), { timeout: 12_000, message: 'the break is gone' });
  assert.ok(!now.includes('bbb222') && now.includes(ONE) && now.includes(TWO), now);
});

test('scene-undo-5 · the scene tab offers «Quitar cambio de escena», and asks only when both scenes have data', async (t) => {
  const { space, browser } = await start(t, [['space-additions/part-2-both-scenes.md', PART_2]]);
  const file = text(space, PART_2);
  await browser.execute(() => document.querySelector('.vv-scene-break .vv-scene-tab').click());
  await eventually(() => page(browser, 'find', 'Quitar cambio de escena', 'dialog'), (hits) => hits.length > 0);
  await page(browser, 'click', 'Quitar cambio de escena', 'dialog');
  await eventually(() => page(browser, 'find', 'Quitar y juntar', 'dialog'), (hits) => hits.length > 0);
  await sleep(500);
  assert.equal(text(space, PART_2), file, 'nothing is written before the author says yes');
  await page(browser, 'click', 'Quitar y juntar', 'dialog');
  const now = await eventually(() => text(space, PART_2), (source) => !source.includes('* * *'), { timeout: 12_000, message: 'the scenes are joined' });
  assert.ok(now.includes('<!-- scene: aaa111\nplace: El puerto\n-->') && !now.includes('bbb222'), now);
});
