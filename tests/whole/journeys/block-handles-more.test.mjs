// gdd:block-handles-9 … block-handles-11 (@assumed, owner request of 18 December): the handle's «Duplicar» and «Eliminar» also work on
// the blocks the editor cannot model; a list item and a table row have a handle of their own; dragging from the left margin selects
// several blocks, which then work with the menu, Backspace, Cmd+D and the grip.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { MORE_PART, blocksOf, chooseEntry, childrenOf, dragGripTo, handleState, hoverBlock, hoverChild, marginSelect, menuLabels, openMenu, order, press, savedPart, topOf } from '../support/blocks.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const FRONT = '---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: 2\n---\n\n';
const UNO = 'Uno. Primero de la parte.';
const TITLE = '# Un título';
const LIST = '*   alfa **fuerte**\n*   beta\n*   gamma';
const NOTE = '<!-- nota suelta -->';
const DOS = 'Dos. Segundo de la parte.';
const RULE = '* * *';
const TRES = 'Tres. Tercero de la parte.[^1]';
const FOOT = '[^1]: Una nota al pie.';
const TABLE = '| Nombre | Edad |\n| ------ | ---- |\n| Iris   | 30   |\n| Theo   | 41   |\n| Nora   | 52   |';
const ALL = [UNO, TITLE, LIST, NOTE, DOS, RULE, TRES, FOOT, TABLE];
const written = (blocks) => `${FRONT}${blocks.join('\n\n')}\n`;
const NAMES = ['Uno', 'Un título', 'alfa fuerteb', '<!-- nota su', 'Dos', 'Escena 2', 'Tres', '[^1]: Una nota', 'Nombre Edad Iris 30 Theo 41 Nora 52'];

async function start(t) {
  const space = makeSpace({ additions: MORE_PART });
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  await openPart(app.browser);
  await eventually(() => order(app.browser), (blocks) => blocks.length === ALL.length, { message: 'the part shows its nine blocks' });
  return { space, browser: app.browser, original: text(space, PART_2) };
}

const undo = async (browser, times = 1) => {
  for (let step = 0; step < times; step += 1) {
    await browser.keys(['Meta', 'z']);
    await sleep(450);
  }
};

/** Waits for the file to be what the author's last undo makes it. */
const becomes = (space, expected) => eventually(() => text(space, PART_2), (source) => source === expected, { timeout: 12_000, message: 'the part is saved as it was' });

test('block-handles-9 · the menu copies and takes away a block the editor cannot model, a footnote definition and a scene break, and Cmd+Z undoes each', async (t) => {
  const { space, browser, original } = await start(t);
  assert.equal(original, written(ALL), 'the fixture is the part the test describes');
  await hoverBlock(browser, 3);
  await openMenu(browser);
  assert.deepEqual((await menuLabels(browser)).slice(0, 4), ['Mover arriba', 'Mover abajo', 'Duplicar', 'Eliminar'], 'nothing is off for a block the editor cannot model');
  await chooseEntry(browser, 'Duplicar');
  assert.equal((await order(browser)).filter((b) => b === '<!-- nota su').length, 2, 'the note is copied right after itself');
  await savedPart(space, original);
  assert.equal(text(space, PART_2), written([UNO, TITLE, LIST, NOTE, NOTE, DOS, RULE, TRES, FOOT, TABLE]), 'the copy is in the file and every other byte is as it was');
  await undo(browser);
  await savedPart(space, written([UNO, TITLE, LIST, NOTE, NOTE, DOS, RULE, TRES, FOOT, TABLE]));
  assert.equal(text(space, PART_2), original, 'Cmd+Z takes the copy away again');
  // Taken away from the menu, the note goes and nothing else moves.
  await hoverBlock(browser, 3);
  await openMenu(browser);
  await chooseEntry(browser, 'Eliminar');
  assert.deepEqual((await order(browser)).includes('<!-- nota su'), false, 'the note is gone');
  await savedPart(space, original);
  assert.equal(text(space, PART_2), written([UNO, TITLE, LIST, DOS, RULE, TRES, FOOT, TABLE]));
  await undo(browser);
  await savedPart(space, written([UNO, TITLE, LIST, DOS, RULE, TRES, FOOT, TABLE]));
  assert.equal(text(space, PART_2), original, 'and Cmd+Z puts it back where it was');
  // The footnote definition, too.
  await hoverBlock(browser, 7);
  await openMenu(browser);
  await chooseEntry(browser, 'Eliminar');
  await savedPart(space, original);
  assert.equal(text(space, PART_2), written([UNO, TITLE, LIST, NOTE, DOS, RULE, TRES, TABLE]));
  await undo(browser);
  await savedPart(space, written([UNO, TITLE, LIST, NOTE, DOS, RULE, TRES, TABLE]));
  assert.equal(text(space, PART_2), original);
  // A scene break is taken away by joining its scenes, as with Backspace, and a copy of it is the break alone.
  await hoverBlock(browser, 5);
  await openMenu(browser);
  await chooseEntry(browser, 'Duplicar');
  assert.equal((await order(browser)).filter((b) => b.startsWith('Escena')).length, 2, 'a second break after the first');
  await savedPart(space, original);
  assert.equal(text(space, PART_2), written([UNO, TITLE, LIST, NOTE, DOS, RULE, RULE, TRES, FOOT, TABLE]));
  await undo(browser);
  await savedPart(space, written([UNO, TITLE, LIST, NOTE, DOS, RULE, RULE, TRES, FOOT, TABLE]));
  await hoverBlock(browser, 5);
  await openMenu(browser);
  await chooseEntry(browser, 'Eliminar');
  await savedPart(space, original);
  assert.ok(!text(space, PART_2).includes(RULE), 'the scene break is gone from the file');
  assert.ok(text(space, PART_2).includes(NOTE) && text(space, PART_2).includes(FOOT), 'and the other blocks are still there');
});

test('block-handles-10 · a list item and a table row have a handle of their own: drag it, or use the menu, and the list keeps the bytes of its other items', async (t) => {
  const { space, browser, original } = await start(t);
  await hoverChild(browser, 2, 1);
  const item = await handleState(browser);
  const box = await browser.execute(() => document.querySelector('.vv-prose').children[2].querySelectorAll(':scope > li')[1].getBoundingClientRect().top);
  assert.ok(item.shown && Math.abs(item.top - box) < 16, 'the handle shows level with the second item, not with the list');
  await openMenu(browser);
  assert.deepEqual(await menuLabels(browser), ['Mover arriba', 'Mover abajo', 'Duplicar', 'Eliminar'], 'an item has no «Convertir en»');
  await chooseEntry(browser, 'Mover abajo');
  assert.deepEqual(await childrenOf(browser, 2), ['alfa fuerte', 'gamma', 'beta']);
  await savedPart(space, original);
  assert.equal(text(space, PART_2), written([UNO, TITLE, '*   alfa **fuerte**\n*   gamma\n*   beta', NOTE, DOS, RULE, TRES, FOOT, TABLE]), 'the other items keep their bytes');
  await undo(browser);
  await becomes(space, original);
  await hoverChild(browser, 2, 2);
  await dragGripTo(browser, (await browser.execute(() => document.querySelector('.vv-prose').children[2].querySelectorAll(':scope > li')[0].getBoundingClientRect().top)) + 2);
  assert.deepEqual(await childrenOf(browser, 2), ['gamma', 'alfa fuerte', 'beta'], 'dragging the last item above the first');
  await savedPart(space, original);
  assert.equal(text(space, PART_2), written([UNO, TITLE, '*   gamma\n*   alfa **fuerte**\n*   beta', NOTE, DOS, RULE, TRES, FOOT, TABLE]));
  await undo(browser);
  await becomes(space, original);
  // A table row moves the same way; the header row has no handle of its own.
  await hoverChild(browser, 8, 3);
  assert.equal((await handleState(browser)).shown, true);
  await dragGripTo(browser, (await browser.execute(() => document.querySelector('.vv-prose').children[8].querySelectorAll('tr')[1].getBoundingClientRect().top)) + 2);
  assert.deepEqual((await childrenOf(browser, 8)).slice(1), ['Nora52', 'Iris30', 'Theo41']);
  await savedPart(space, original);
  assert.equal(text(space, PART_2), written([UNO, TITLE, LIST, NOTE, DOS, RULE, TRES, FOOT, '| Nombre | Edad |\n| ------ | ---- |\n| Nora   | 52   |\n| Iris   | 30   |\n| Theo   | 41   |']));
  await undo(browser);
  await becomes(space, original);
  // Duplicate and take away an item from its menu; the last item of a list stays.
  await hoverChild(browser, 2, 0);
  await openMenu(browser);
  await chooseEntry(browser, 'Duplicar');
  assert.deepEqual(await childrenOf(browser, 2), ['alfa fuerte', 'alfa fuerte', 'beta', 'gamma']);
  await hoverChild(browser, 2, 3);
  await openMenu(browser);
  await chooseEntry(browser, 'Eliminar');
  assert.deepEqual(await childrenOf(browser, 2), ['alfa fuerte', 'alfa fuerte', 'beta']);
  await savedPart(space, original);
  assert.equal(text(space, PART_2), written([UNO, TITLE, '*   alfa **fuerte**\n*   alfa **fuerte**\n*   beta', NOTE, DOS, RULE, TRES, FOOT, TABLE]));
});

test('block-handles-11 · dragging from the left margin selects several blocks, and the selection works with Backspace, Cmd+D, the menu and the grip', async (t) => {
  const { space, browser, original } = await start(t);
  await marginSelect(browser, 0, 2);
  assert.deepEqual((await blocksOf(browser)).map((b) => b.selected), [true, true, true, false, false, false, false, false, false], 'the three blocks the pointer went over are selected');
  assert.equal((await handleState(browser)).shown, true, 'and the handle shows for them');
  await press(browser, 'd', ['meta']);
  assert.deepEqual((await order(browser)).slice(0, 7), ['Uno', 'Un título', 'alfa fuerteb', 'Uno', 'Un título', 'alfa fuerteb', '<!-- nota su'], 'Cmd+D copies the three blocks');
  await savedPart(space, original);
  assert.equal(text(space, PART_2), written([UNO, TITLE, LIST, UNO, TITLE, LIST, NOTE, DOS, RULE, TRES, FOOT, TABLE]));
  await press(browser, 'Backspace');
  assert.deepEqual((await order(browser)).slice(0, 4), ['Uno', 'Un título', 'alfa fuerteb', '<!-- nota su'], 'Backspace takes the copies away');
  // Dragging the grip moves the whole selection.
  await marginSelect(browser, 0, 1);
  await dragGripTo(browser, (await topOf(browser, 4)) + 2);
  assert.deepEqual((await order(browser)).slice(0, 5), ['alfa fuerteb', '<!-- nota su', 'Uno', 'Un título', 'Dos'], 'the two selected blocks move together');
  // The menu acts on the selection.
  await openMenu(browser);
  assert.deepEqual(await menuLabels(browser), ['Mover arriba', 'Mover abajo', 'Duplicar', 'Eliminar'], 'the menu of a selection has no «Convertir en»');
  await chooseEntry(browser, 'Eliminar');
  assert.deepEqual((await order(browser)).slice(0, 3), ['alfa fuerteb', '<!-- nota su', 'Dos'], 'Eliminar takes the two selected blocks away');
  await undo(browser, 4);
});

test('block-handles-12 · a selection that holds a scene break is not taken away with Backspace', async (t) => {
  const { space, browser } = await start(t);
  await marginSelect(browser, 4, 6);
  assert.equal((await blocksOf(browser)).filter((b) => b.selected).length, 3);
  await press(browser, 'Backspace');
  assert.equal((await order(browser)).length, ALL.length, 'nothing went: a scene break is taken away on its own');
  await sleep(1500);
  assert.equal(text(space, PART_2), written(ALL));
});
