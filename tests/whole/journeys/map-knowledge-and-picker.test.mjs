// gdd:knowledge-1 knowledge-2 knowledge-3 knowledge-4 picker-1 picker-2 picker-3
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { inMaps, openMap, selectChapter, write } from '../support/maps.mjs';
import { chooseFromNodeMenu } from '../support/root-actions.mjs';
import { eventually, page } from '../support/ui.mjs';

const EPISODE = 'tidewater/branches/ep3-harvest-festival';
const START = 'tidewater/branches/ep2-start';

/** A part of chapter 5 that is not published (Theo learns there), a chapter with nothing in it, and an earlier episode. */
function seedMore(space) {
  write(space, `${EPISODE}/ch-05-iris/part-2.md`, 'type: Branch\nx-vivarium-level: part\nx-vivarium-order: 2\nstatus: draft\ntitle: Aparte', 'Theo vio Las cartas.');
  write(space, `${EPISODE}/ch-06-vacio/branch.md`, 'type: Branch\nx-vivarium-level: chapter\nx-vivarium-order: 6\nstatus: draft\ntitle: Vacío');
  write(space, `${START}/branch.md`, 'type: Branch\nx-vivarium-level: episode\nx-vivarium-order: 2\ntitle: Inicio', 'El pueblo antes de la fiesta.');
  for (const order of [1, 2, 3]) {
    write(space, `${START}/ch-0${order}/branch.md`, `type: Branch\nx-vivarium-level: chapter\nx-vivarium-order: ${order}\ntitle: Antes`);
    write(space, `${START}/ch-0${order}/part-1.md`, 'type: Branch\nx-vivarium-level: part\nx-vivarium-order: 1\nstatus: stable\ntitle: Un recuerdo', 'Iris miraba el mar.');
  }
}

const panel = (browser) => browser.execute(() => document.querySelector('vv-map-knowledge')?.innerText.replace(/\s+/g, ' ').trim() ?? '');
const rows = (browser) => browser.execute(() => [...document.querySelectorAll('vv-map-knowledge li')].map((row) => row.innerText.replace(/\s+/g, ' ').trim()));

test('knowledge-1, knowledge-2 and knowledge-3 · a character lists what she knows chapter by chapter, marks a draft source, and a row opens its map', () => inMaps(async (browser) => {
  await openMap(browser);
  await chooseFromNodeMenu(browser, 'Nora Vance', 'knows');
  await eventually(() => rows(browser), (lines) => lines.length > 0, { message: 'the list' });
  assert.match(await panel(browser), /^qué sabe nora vance/i);
  const lines = await rows(browser);
  assert.ok(lines.some((line) => /Capítulo 2.*No sabe: Las cartas/.test(line)), 'chapter 2: does not know yet');
  assert.ok(lines.some((line) => /Capítulo 3.*Sabe: Las cartas/.test(line)), 'chapter 3: knows');
  await chooseFromNodeMenu(browser, 'Theo', 'knows');
  await eventually(() => rows(browser), (found) => found.some((line) => /Capítulo 5.*Las cartas · borrador/.test(line)), { message: 'the draft source is marked' });
  await browser.execute(() => [...document.querySelectorAll('vv-map-knowledge li button')].find((row) => row.innerText.includes('Capítulo 5')).click());
  await eventually(() => page(browser, 'shownText', 'titleBar'), (title) => title.includes('Capítulo 5'), { message: 'the map of that chapter' });
}, undefined, seedMore));

test('knowledge-4 · a secret lists who knows it and who does not yet', () => inMaps(async (browser) => {
  await openMap(browser);
  await chooseFromNodeMenu(browser, 'Las cartas', 'knows');
  await eventually(() => rows(browser), (lines) => lines.length > 0, { message: 'the list' });
  assert.match(await panel(browser), /^quién conoce «las cartas»/i);
  assert.ok((await rows(browser)).some((line) => /Lo saben: .*Iris/.test(line)));
}, undefined, seedMore));

test('picker-1, picker-2 and picker-3 · chapters sit under their episode, draft and empty ones say so, and earlier episodes fold into a range', () => inMaps(async (browser) => {
  await openMap(browser);
  await browser.execute(() => [...document.querySelectorAll('vv-map ki-button')].find((button) => button.textContent.trim().startsWith('Capítulo')).click());
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map-picker button'))), Boolean, { message: 'the picker' });
  await selectChapter(browser, 'Capítulo 5');
  assert.equal(await browser.execute(() => document.querySelector('vv-map-picker button').textContent.trim()), 'Episodio 3 · Capítulo 5');
  await browser.execute(() => document.querySelector('vv-map-picker button').click());
  const menu = () => browser.execute(() => {
    const open = document.querySelector('vv-map-picker ki-menu');
    if (!open?.open) return null;
    return [...open.querySelectorAll('ki-menu-group')].map((group) => ({
      heading: group.label,
      rows: [...group.querySelectorAll('ki-menu-item')].map((item) => ({
        text: item.textContent.trim(), checked: item.checked, disabled: item.disabled, word: item.shortcut,
      })),
    }));
  });
  const groups = await eventually(menu, Boolean, { message: 'the open picker' });
  const current = groups.find((group) => group.heading === 'Episodio 3');
  assert.deepEqual(current.rows.map((row) => row.text), ['Capítulo 2', 'Capítulo 3', 'Capítulo 5', 'Capítulo 6']);
  assert.deepEqual(current.rows.find((row) => row.text === 'Capítulo 5'), { text: 'Capítulo 5', checked: true, disabled: false, word: 'borrador' });
  assert.deepEqual(current.rows.find((row) => row.text === 'Capítulo 6'), { text: 'Capítulo 6', checked: false, disabled: true, word: 'vacío' });
  const older = groups.find((group) => group.heading === 'Episodio 2' || group.heading === 'Inicio');
  assert.deepEqual(older.rows.map((row) => row.text), ['Capítulo 1 a 3…']);
  await browser.execute(() => [...document.querySelectorAll('vv-map-picker ki-menu-item')].find((item) => item.textContent.trim() === 'Capítulo 1 a 3…').shadowRoot.querySelector('[part~=item]').click());
  const opened = await eventually(menu, (list) => list?.some((group) => group.heading === older.heading && group.rows.length === 3), { message: 'the range opened in place' });
  assert.deepEqual(opened.find((group) => group.heading === older.heading).rows.map((row) => row.text), ['Capítulo 1', 'Capítulo 2', 'Capítulo 3']);
}, undefined, seedMore));
