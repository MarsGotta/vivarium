// gdd:block-handles-1 … block-handles-8 (@assumed, owner request of 17 December): the editor's blocks have a handle, as in Notion.
// Hovering a block shows «+» and «⋮⋮» at its left, never while the author types; dragging the grip reorders the blocks and the
// file follows byte for byte; the grip's menu and the keys move, copy and take blocks away; a protected part has no handle.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { BLOCKS_PART, blocksOf, bottomOf, chooseEntry, dragGripTo, handleState, hoverBlock, menuLabels, openMenu, marginSelect, order, press, savedPart, topOf } from '../support/blocks.mjs';
import { offered } from '../support/insert.mjs';
import { PART_2 } from '../support/paths.mjs';
import { git, makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, openWork, page } from '../support/ui.mjs';
import { showText } from '../support/document-views.mjs';

const BLOCK_1 = 'Uno. El muelle olía a sal y a gasóleo frío.';
const BLOCK_2 = 'Dos. La luz se rompía sobre el agua.';
const BLOCK_3 = 'Tres. Nora contaba las barcas amarradas.';
const RULE = '* * *';
const CUATRO = 'Cuatro. Después de la pausa nadie habló.';
const NOTE = '<!-- nota suelta del archivo -->';
const CINCO = 'Cinco. El último párrafo de la parte.';
const FRONT = '---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: 2\n---\n\n';
const ALL = [BLOCK_1, BLOCK_2, BLOCK_3, RULE, CUATRO, NOTE, CINCO];
const written = (blocks) => `${FRONT}${blocks.join('\n\n')}\n`;

/** The blocks of the file as it stands: what is between the front matter and the end, parted at each blank line. */
const fileBlocks = (space) => text(space, PART_2).slice(FRONT.length).trim().split(/\n{2,}/);

async function start(t, { edit = (source) => source } = {}) {
  const space = makeSpace({ additions: BLOCKS_PART });
  if (edit(text(space, PART_2)) !== text(space, PART_2)) {
    writeFileSync(path.join(space, PART_2), edit(text(space, PART_2)));
    git(space, 'commit', '-qam', 'Edited');
  }
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  await openPart(app.browser);
  await eventually(() => order(app.browser), (blocks) => blocks.length === ALL.length, { message: 'the part shows its seven blocks' });
  return { space, browser: app.browser, original: text(space, PART_2) };
}

test('block-handles-1 · hovering a block shows «+» and «⋮⋮» at its left, and typing hides them until the pointer moves', async (t) => {
  const { browser } = await start(t);
  assert.equal((await handleState(browser)).shown, false, 'no handle before the pointer is on a block');
  await hoverBlock(browser, 2);
  const shown = await handleState(browser);
  assert.equal(shown.shown, true, 'the handle shows on the block under the pointer');
  const box = await browser.execute(() => {
    const p = document.querySelector('.vv-prose').children[2].getBoundingClientRect();
    return { left: p.left, top: p.top, bottom: p.bottom };
  });
  assert.ok(shown.right <= box.left, 'the handle is at the left of the block, outside the text');
  assert.ok(shown.top >= box.top - 8 && shown.top <= box.bottom, 'and level with the block');
  assert.deepEqual(await browser.execute(() => [...document.querySelectorAll('.vv-handle button')].map((b) => b.getAttribute('aria-label'))), ['Insertar un bloque debajo', 'Arrastra para mover el bloque. Púlsalo para ver sus acciones.']);
  await page(browser, 'caret', 1, 'end');
  await page(browser, 'insert', 'x');
  await sleep(300);
  assert.equal((await handleState(browser)).shown, false, 'the handle goes while the author types');
  await hoverBlock(browser, 4);
  assert.equal((await handleState(browser)).shown, true, 'and comes back when the pointer moves');
});

test('block-handles-2 · dragging a paragraph by its grip puts it where the moss line was, and the file holds every block byte for byte', async (t) => {
  const { space, browser, original } = await start(t);
  await hoverBlock(browser, 2);
  await dragGripTo(browser, (await topOf(browser, 0)) + 2, { release: false });
  assert.equal(await browser.execute(() => document.querySelector('.vv-handle').hidden), true, 'the handle leaves the source block while it is dragged');
  assert.deepEqual(await browser.execute(() => {
    const line = document.querySelector('.vv-block-drop');
    return [line.hidden, document.querySelector('.vv-prose').children[2].classList.contains('vv-block-lifted')];
  }), [false, true], 'the drop line shows and the block lifted is dimmed while it is dragged');
  await browser.execute(() => window.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, pointerId: 1 })));
  await sleep(300);
  assert.deepEqual((await order(browser)).slice(0, 4), ['Tres', 'Uno', 'Dos', 'Escena 2'], 'the paragraph is now first');
  assert.equal((await blocksOf(browser))[0].selected, true, 'and stays selected, in moss');
  await savedPart(space, original);
  assert.deepEqual(fileBlocks(space), [BLOCK_3, BLOCK_1, BLOCK_2, RULE, CUATRO, NOTE, CINCO], 'the file holds the same blocks in the new order');
  assert.equal(text(space, PART_2), written([BLOCK_3, BLOCK_1, BLOCK_2, RULE, CUATRO, NOTE, CINCO]), 'and not one byte more or less');
  await browser.keys(['Meta', 'z']);
  await eventually(() => order(browser), (blocks) => blocks[0] === 'Uno', { message: 'Cmd+Z puts the paragraph back' });
  await savedPart(space, written([BLOCK_3, BLOCK_1, BLOCK_2, RULE, CUATRO, NOTE, CINCO]));
  assert.equal(text(space, PART_2), original, 'the undo restores the file to the byte');
});

test('block-handles-3 · a block the editor cannot model and a scene break move too, keeping their bytes; a block dropped where it already is changes nothing', async (t) => {
  const { space, browser, original } = await start(t);
  await hoverBlock(browser, 5);
  await dragGripTo(browser, (await topOf(browser, 4)) + 2);
  assert.deepEqual(await order(browser), ['Uno', 'Dos', 'Tres', 'Escena 2', '<!-- nota su', 'Cuatro', 'Cinco'], 'the read-only note goes above «Cuatro»');
  await hoverBlock(browser, 3);
  await dragGripTo(browser, (await topOf(browser, 1)) + 2);
  assert.deepEqual(await order(browser), ['Uno', 'Escena 2', 'Dos', 'Tres', '<!-- nota su', 'Cuatro', 'Cinco'], 'the scene break goes up and keeps its place in the count of scenes');
  await savedPart(space, original);
  assert.deepEqual(fileBlocks(space), [BLOCK_1, RULE, BLOCK_2, BLOCK_3, NOTE, CUATRO, CINCO]);
  const saved = text(space, PART_2);
  await hoverBlock(browser, 2);
  await dragGripTo(browser, (await bottomOf(browser, 2)) - 2);
  await sleep(1500);
  assert.equal(text(space, PART_2), saved, 'dropping a block on itself writes nothing');
});

test('block-handles-4 · the grip\'s menu moves a block down, duplicates it and takes it away, each undone with Cmd+Z', async (t) => {
  const { space, browser, original } = await start(t);
  const open = async (index) => {
    await hoverBlock(browser, index);
    await openMenu(browser);
  };
  const choose = async (label) => {
    await browser.execute((label) => {
      const item = [...document.querySelectorAll('.vv-blocks-host ki-menu-item')].find((i) => i.textContent.trim() === label);
      item.shadowRoot.querySelector('[part="item"]').click();
    }, label);
    await sleep(400);
  };
  await open(0);
  assert.deepEqual(await browser.execute(() => [...document.querySelectorAll('.vv-blocks-host ki-menu-item')].map((i) => i.textContent.trim() + (i.disabled ? ' (off)' : ''))),
    // P21 adds «Añadir a una raíz…», between «Convertir en» and «Comentar».
    ['Convertir en', 'Añadir a una raíz…', 'Comentar', 'Solo para mí', 'Duplicar', 'Subir (off)', 'Bajar', 'Eliminar'], 'the menu of InsertarEstados «El asa de un bloque», and the first block cannot go up');
  assert.deepEqual(await browser.execute(() => [document.querySelector('.vv-handle-grip').hasAttribute('data-open'), document.querySelectorAll('.vv-prose .vv-block-acting').length]), [true, 1], 'the grip stays tinted and the block washed while the menu is open');
  await choose('Bajar');
  assert.deepEqual((await order(browser)).slice(0, 3), ['Dos', 'Uno', 'Tres']);
  await open(1);
  await choose('Duplicar');
  assert.deepEqual((await order(browser)).slice(0, 4), ['Dos', 'Uno', 'Uno', 'Tres'], 'a copy is put right after the block');
  await open(0);
  await choose('Eliminar');
  assert.deepEqual((await order(browser)).slice(0, 3), ['Uno', 'Uno', 'Tres'], 'the block is gone');
  await eventually(() => fileBlocks(space).join('\n'), (blocks) => blocks === [BLOCK_1, BLOCK_1, BLOCK_3, RULE, CUATRO, NOTE, CINCO].join('\n'), { timeout: 12_000, message: 'the file says the three changes' });
  for (let step = 0; step < 3; step += 1) {
    await browser.keys(['Meta', 'z']);
    await sleep(500);
  }
  await eventually(() => order(browser), (blocks) => blocks.join() === ['Uno', 'Dos', 'Tres', 'Escena 2', 'Cuatro', '<!-- nota su', 'Cinco'].join(), { message: 'three Cmd+Z give back the part' });
  await savedPart(space, written([BLOCK_1, BLOCK_1, BLOCK_3, RULE, CUATRO, NOTE, CINCO]));
  assert.equal(text(space, PART_2), original, 'the file is as it was');
});

test('block-handles-5 · Option+Up/Down move the block, Esc selects it, Shift+Down extends, Backspace takes the selection away, Cmd+D copies, and Cmd+Z undoes each', async (t) => {
  const { space, browser, original } = await start(t);
  await page(browser, 'caret', 1, 'end');
  await press(browser, 'ArrowDown', ['alt']);
  assert.deepEqual((await order(browser)).slice(0, 3), ['Uno', 'Tres', 'Dos'], 'Option+Down moves the block under the caret one place down');
  await press(browser, 'ArrowUp', ['alt']);
  await press(browser, 'ArrowUp', ['alt']);
  assert.deepEqual((await order(browser)).slice(0, 3), ['Dos', 'Uno', 'Tres'], 'and Option+Up moves it up');
  await press(browser, 'ArrowUp', ['alt']);
  assert.deepEqual((await order(browser)).slice(0, 3), ['Dos', 'Uno', 'Tres'], 'the first block does not go higher');
  await press(browser, 'Escape');
  assert.deepEqual((await blocksOf(browser)).map((b) => b.selected).slice(0, 3), [true, false, false], 'Esc selects the block');
  await press(browser, 'ArrowDown', ['shift']);
  assert.deepEqual((await blocksOf(browser)).map((b) => b.selected).slice(0, 3), [true, true, false], 'Shift+Down extends the selection');
  await press(browser, 'ArrowDown', ['alt']);
  assert.deepEqual((await order(browser)).slice(0, 3), ['Tres', 'Dos', 'Uno'], 'the two selected blocks move together');
  await press(browser, 'Backspace');
  assert.deepEqual((await order(browser)).slice(0, 2), ['Tres', 'Escena 2'], 'Backspace takes the two selected blocks away');
  await press(browser, 'Escape');
  await press(browser, 'd', ['meta']);
  assert.deepEqual((await order(browser)).slice(0, 3), ['Tres', 'Tres', 'Escena 2'], 'Cmd+D copies the block');
  await savedPart(space, original);
  assert.deepEqual(fileBlocks(space), [BLOCK_3, BLOCK_3, RULE, CUATRO, NOTE, CINCO]);
  for (let step = 0; step < 6; step += 1) {
    await browser.keys(['Meta', 'z']);
    await sleep(400);
  }
  await eventually(() => order(browser), (blocks) => blocks.join() === ['Uno', 'Dos', 'Tres', 'Escena 2', 'Cuatro', '<!-- nota su', 'Cinco'].join(), { message: 'Cmd+Z undoes every step' });
  await savedPart(space, written([BLOCK_3, BLOCK_3, RULE, CUATRO, NOTE, CINCO]));
  assert.equal(text(space, PART_2), original);
});

test('block-handles-6 · «+» opens the «/» menu in a new line under the block, and nothing is written if the author leaves it', async (t) => {
  const { space, browser, original } = await start(t);
  await hoverBlock(browser, 1);
  await browser.execute(() => document.querySelector('.vv-handle-add').click());
  await eventually(() => page(browser, 'find', 'Cambio de escena', null), (hits) => hits.length > 0, { message: 'the «/» menu is open' });
  const lines = await order(browser);
  assert.deepEqual([lines[0], lines[1], lines[2][0], lines[3]], ['Uno', 'Dos', '/', 'Tres'], 'a new line holding the slash sits under the block');
  assert.equal((await offered(browser))[0], 'Cambio de escena', 'the menu is the one of a part, with the blocks of its kit first');
  await browser.keys('Escape');
  await browser.execute(() => document.execCommand('delete'));
  await sleep(2500);
  assert.equal(text(space, PART_2), original, 'an empty line the author leaves says nothing in the file');
});

test('block-handles-7 · in an approved part there is no handle, only a lock that says why, and no key moves a block', async (t) => {
  const { space, browser } = await start(t, { edit: (source) => source.replace('status: draft', 'status: approved') });
  const approved = text(space, PART_2);
  await hoverBlock(browser, 2);
  const state = await handleState(browser);
  assert.equal(state.mode, 'locked', 'the handle is only the lock');
  assert.equal(await browser.execute(() => getComputedStyle(document.querySelector('.vv-handle-grip')).display), 'none', 'no grip');
  assert.equal(await browser.execute(() => getComputedStyle(document.querySelector('.vv-handle-add')).display), 'none', 'no «+»');
  assert.equal(await browser.execute(() => document.querySelector('.vv-handle-lock').title), 'El texto está protegido: desbloquéalo para mover o cambiar bloques.');
  await press(browser, 'ArrowDown', ['alt']);
  await press(browser, 'Escape');
  await marginSelect(browser, 0, 2);
  await sleep(400);
  assert.deepEqual((await order(browser)).slice(0, 3), ['Uno', 'Dos', 'Tres'], 'no block moved');
  assert.ok((await blocksOf(browser)).every((b) => !b.selected), 'and none was selected');
  await sleep(1500);
  assert.equal(text(space, PART_2), approved);
});

test('block-handles-8 · in a document the grip\'s menu also turns a block into a title, a list or a quote, and the file follows', async (t) => {
  const space = makeSpace();
  t.after(() => removeSpace(space));
  const file = path.join(space, 'tidewater', 'tone.md');
  writeFileSync(file, '---\ntype: Tone\n---\n\nFrases cortas.\n\nNada de adverbios.\n\nLa voz es de Nora.\n');
  git(space, 'add', '-A');
  git(space, 'commit', '-qm', 'Tono');
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openWork(browser);
  await page(browser, 'click', 'Raíces', 'navigator');
  await sleep(400);
  await page(browser, 'click', 'Tono', 'navigator');
  // P19: the Tono opens in its Vista; this check works in its text, which «Texto» shows.
  await showText(browser);
  await eventually(() => order(browser), (blocks) => blocks.length === 3, { message: 'the Tono opens in the editor' });
  await hoverBlock(browser, 1);
  await openMenu(browser);
  // P21 adds «Añadir a una raíz…», between «Convertir en» and «Comentar».
  assert.deepEqual(await menuLabels(browser), ['Convertir en', 'Añadir a una raíz…', 'Comentar', 'Duplicar', 'Subir', 'Bajar', 'Eliminar']);
  await chooseEntry(browser, 'Convertir en');
  // InsertarEstados «Convertir en»: only the forms that lose nothing.
  assert.deepEqual(await menuLabels(browser), ['Texto', 'Título 1', 'Título 2', 'Título 3', 'Lista', 'Lista de tareas', 'Desplegable', 'Cita', 'Aviso destacado']);
  await chooseEntry(browser, 'Título 1');
  await eventually(() => browser.execute(() => document.querySelector('.vv-prose').children[1].localName), (tag) => tag === 'h1', { message: 'the block is a title' });
  const saved = await eventually(() => text(space, 'tidewater/tone.md'), (source) => source.includes('# Nada de adverbios.'), { timeout: 12_000, message: 'the Tono is saved' });
  assert.equal(saved, '---\ntype: Tone\n---\n\nFrases cortas.\n\n# Nada de adverbios.\n\nLa voz es de Nora.\n');
});
