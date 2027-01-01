// gdd:pubstate-1 … pubstate-11, calendar-1 … calendar-4 — One publication state in each part's own front
// matter: approved, scheduled with a day, published with a day; what shows it; the calendar; and the lock.
import assert from 'node:assert/strict';
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { HEADER_DATE, openPart } from '../support/appearance.mjs';
import { deliveryLine } from '../support/library-entry.mjs';
import { assertSameBytes } from '../support/bytes.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { PART_2 } from '../support/paths.mjs';
import { refuseNext } from '../support/refusals.mjs';
import {
  DAY, DECISIONS, NOW, PART_1, WORK, decisions, enterDay, fieldsOf, lockLine, makeStateSpace, pressState, proseBlocks, withState,
} from '../support/publication.mjs';
import { dismissCycleClose, openDialogFromTitleBar, pressConfirm } from '../support/publish.mjs';
import { bytes, removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { closeWork, eventually, openBranch, page, waitForLibrary, openView, pageOnce, openVistas } from '../support/ui.mjs';
import { answersHeld, slow } from '../support/waits.mjs';

const ENV = { VIVARIUM_DEBUG_NOW: NOW };

async function launch(t, options = {}) {
  const space = makeStateSpace(options);
  t.after(() => removeSpace(space));
  // No model is connected here: approving writes to the history that the second reading was not made.
  const claude = fakeClaude({ state: 'missing' });
  t.after(() => claude.close());
  const app = await launchApp(space, { env: { ...claude.env, ...ENV } });
  t.after(() => app.close());
  return { space, browser: app.browser };
}

const row = async (browser, label) => (await page(browser, 'rows')).find((entry) => entry.label === label);

test('pubstate-1 · approving a draft writes one line in its front matter and shows it', async (t) => {
  const { space, browser } = await launch(t);
  const original = bytes(space, PART_2);
  await openPart(browser);
  const before = snapshot(space);
  await pressState(browser, 'Aprobar');
  await eventually(() => page(browser, 'find', 'Aprobada', 'editor'), (matches) => matches.length === 1, { message: 'the badge' });
  assert.equal(fieldsOf(space).status, 'approved');
  assertSameBytes(bytes(space, PART_2), withState(original, 'approved'), 'only the status line changed');
  // Only the part's front matter changes in the author's files; the history of the part says no second reading was made: it is off until two models are connected.
  assert.deepEqual(snapshotDiff(before, snapshot(space)).split('\n').filter((line) => !line.includes('.vivarium')), [`changed ${PART_2}`]);
  assert.deepEqual(decisions(space).filter((line) => line.kind === 'secondReading').map((line) => line.reason), ['off']);
  assert.equal((await row(browser, 'Parte (II)')).status, 'aprobada');
});

test('pubstate-2 · scheduling an approved part gives it its day in the same front matter', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'approved' } });
  const original = bytes(space, PART_2);
  await openPart(browser);
  // P16: «Programada» is Aprobada with its day; the words ask for a date, and the file keeps what it held before.
  await pressState(browser, 'Poner fecha…');
  await enterDay(browser, DAY);
  await page(browser, 'click', 'Poner fecha', 'dialog');
  await eventually(() => page(browser, 'find', 'Prevista sáb 19 dic', 'editor'), (matches) => matches.length === 1, { message: 'the planned day', timeout: 30_000 });
  const fields = fieldsOf(space);
  assert.equal(fields.status, 'scheduled');
  assert.equal(fields['x-vivarium-planned'], DAY);
  assertSameBytes(bytes(space, PART_2), withState(original, 'scheduled', { planned: DAY }), 'only the status and the day changed');
  assert.equal((await page(browser, 'find', 'Programada', 'editor')).length, 0);
  assert.equal((await row(browser, 'Parte (II)')).status, 'aprobada');
});

test('pubstate-3 · clearing the day of a scheduled part makes it approved again', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'scheduled', planned: DAY } });
  await openPart(browser);
  await page(browser, 'click', HEADER_DATE.replace('vie 12 dic', 'sáb 19 dic'), 'editor');
  await eventually(() => page(browser, 'find', 'Quitar fecha', 'dialog'), (matches) => matches.length > 0, { message: 'the button that takes the day away' });
  await page(browser, 'click', 'Quitar fecha', 'dialog');
  await eventually(() => page(browser, 'shownWords', 'editor'), (words) => words.includes('Sin fecha'), { message: 'no date in the header' });
  const fields = fieldsOf(space);
  assert.equal(fields.status, 'approved');
  assert.equal(fields['x-vivarium-planned'], undefined);
});

test('pubstate-4 · marking a scheduled part as published dates it and leaves one state', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'scheduled', planned: DAY } });
  await openPart(browser);
  await openDialogFromTitleBar(browser);
  await pressConfirm(browser);
  await dismissCycleClose(browser);
  const fields = fieldsOf(space);
  assert.equal(fields.status, 'stable');
  assert.equal(fields['x-vivarium-published'], '2026-12-12');
  await eventually(() => page(browser, 'find', 'Publicada', 'editor'), (matches) => matches.length === 1, { message: 'the badge' });
  // The state is the badge, and «⋯» offers nothing to change it on a published part (R51 of the design review).
  for (const label of ['Aprobar', 'Poner fecha…', 'Cambiar la fecha…']) {
    assert.equal((await page(browser, 'find', label, null)).length, 0, `no «${label}» for a published part`);
  }
  assert.equal((await row(browser, 'Parte (II)')).status, 'publicada');
});

test('pubstate-5 · going back to a draft makes the text writable again', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'approved' } });
  await openPart(browser);
  assert.equal((await proseBlocks(browser)).some((block) => block.editable), false, 'approved text cannot be typed into');
  await pressState(browser, 'Poner fecha…');
  await eventually(() => page(browser, 'find', 'Volver a borrador', 'dialog'), (matches) => matches.length > 0);
  await page(browser, 'click', 'Volver a borrador', 'dialog');
  await eventually(() => proseBlocks(browser), (blocks) => blocks.some((block) => block.editable), { message: 'the text is writable' });
  assert.equal(fieldsOf(space).status, 'draft');
  assert.equal(await lockLine(browser), null);
});

test('pubstate-6 · the navigator and the library read the same scheduled state', async (t) => {
  const { browser } = await launch(t, { part2: { status: 'scheduled', planned: DAY } });
  await openPart(browser);
  assert.equal((await row(browser, 'Parte (II)')).status, 'aprobada');
  await closeWork(browser);
  await waitForLibrary(browser);
  // 13 December decision, PropBiblioteca: the library lists no deliveries; the tree's card says the day the scheduled state holds.
  const line = await eventually(() => deliveryLine(browser), Boolean, { message: 'the card of the tree says the scheduled day' });
  assert.equal(line.text, 'Próxima entrega prevista: sáb 19 dic');
});

test('pubstate-7 · a state another program wrote shows when the part is opened', async (t) => {
  const { browser } = await launch(t, { part2: { status: 'approved' } });
  await openPart(browser);
  assert.equal((await page(browser, 'find', 'Aprobada', 'editor')).length, 1);
  assert.equal(await lockLine(browser), 'El texto aprobado está protegido.');
});

test('pubstate-8 · approved text cannot be typed into and says why', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'approved' } });
  const original = bytes(space, PART_2);
  await openPart(browser);
  assert.equal(await lockLine(browser), 'El texto aprobado está protegido.');
  assert.equal((await page(browser, 'find', 'Editar igualmente', 'editor')).length, 1);
  assert.equal((await proseBlocks(browser)).some((block) => block.editable), false);
  await page(browser, 'typeInsideBlock', 'El muelle', 'xx').catch(() => undefined);
  await new Promise((resolve) => setTimeout(resolve, 2500));
  assertSameBytes(bytes(space, PART_2), original, 'nothing was typed or saved');
});

// P16, «La cambiaste después de aprobarla»: an approved part the author changes after unlocking it is a draft again.
test('pubstate-9 and pubstate-10 · E73 · unlocking is recorded first, and an approved part that is changed is a draft again', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'approved' } });
  await openPart(browser);
  await page(browser, 'click', 'Editar igualmente', 'editor');
  await eventually(() => proseBlocks(browser), (blocks) => blocks.some((block) => block.editable), { message: 'the text is writable' });
  const unlocks = decisions(space).filter((line) => line.kind === 'unlock');
  assert.equal(unlocks.length, 1, `one unlock entry in ${DECISIONS}`);
  assert.deepEqual([unlocks[0].branch, unlocks[0].date, unlocks[0].state], ['branches/ep3-harvest-festival/ch-05-iris/part-2.md', '2026-12-12', 'approved']);
  assert.equal(await lockLine(browser), null);
  await page(browser, 'typeInsideBlock', 'El muelle', 'Ya ');
  await eventually(() => bytes(space, PART_2).toString(), (source) => source.includes('Ya '), { message: 'the word is saved', timeout: 15_000 });
  // The state is written right after the words are.
  await eventually(() => fieldsOf(space).status, (status) => status === 'draft', { message: 'the changed text is approved again by her, not by itself' });
  await openBranch(browser, 'Parte (I)');
  await openBranch(browser, 'Parte (II)');
  assert.equal(await lockLine(browser), null);
});

test('pubstate-12 · the text stays closed while a change of the part is on its way, whatever is pressed meanwhile', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'approved' } });
  const writable = async () => (await proseBlocks(browser)).some((block) => block.editable);
  await openPart(browser);
  await page(browser, 'click', 'Editar igualmente', 'editor');
  await eventually(writable, Boolean, { message: 'the text is writable' });
  await slow(browser, 'rename_branch', 4_000);
  await browser.execute(() => document.querySelector('main vv-editable-title h1 button').click());
  await eventually(() => browser.execute(() => {
    const field = document.querySelector('main vv-editable-title input');
    if (!field) return false;
    field.value = 'El último ferry';
    field.dispatchEvent(new InputEvent('input', { bubbles: true, data: field.value }));
    return field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true })) || true;
  }), Boolean, { message: 'the title as a field' });
  await eventually(() => answersHeld(browser), (held) => held === 1, { message: 'the new title on its way' });
  assert.equal(await writable(), false, 'the change holds the text');
  await pressState(browser, 'Poner fecha…');
  await eventually(() => page(browser, 'find', 'Volver a borrador', 'dialog'), (matches) => matches.length > 0);
  await page(browser, 'click', 'Volver a borrador', 'dialog');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-publication-state [role="status"]'))), Boolean, { message: 'the state says it was not changed' });
  assert.equal(await writable(), false, 'and what she types now would be lost: the text is still closed');
  await eventually(() => answersHeld(browser), (held) => held === 0, { message: 'the new title written' });
  // The part is still the one she unlocked: its new title does not ask for her leave again.
  await eventually(writable, Boolean, { message: 'the text is writable again' });
  assert.equal(await lockLine(browser), null);
  assert.equal(fieldsOf(space).status, 'approved');
});

// The engine keeps a part she unlocked open to her until she leaves it or approves it again: a day given to it changes neither.
test('pubstate-13 · an approved part she unlocked stays open to her when it is given its day', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'approved' } });
  const writable = async () => (await proseBlocks(browser)).some((block) => block.editable);
  await openPart(browser);
  await page(browser, 'click', 'Editar igualmente', 'editor');
  await eventually(writable, Boolean, { message: 'the text is writable' });
  await pressState(browser, 'Poner fecha…');
  await enterDay(browser, DAY);
  await page(browser, 'click', 'Poner fecha', 'dialog');
  await eventually(() => page(browser, 'find', 'Prevista sáb 19 dic', 'editor'), (matches) => matches.length === 1, { message: 'the planned day', timeout: 30_000 });
  assert.equal(fieldsOf(space).status, 'scheduled');
  assert.equal(await lockLine(browser), null, 'she is not asked for her leave again');
  assert.equal(await writable(), true);
});

test('pubstate-11 · a published part is locked too', async (t) => {
  const { browser } = await launch(t, { part1: { status: 'stable', published: '2026-12-05' } });
  await openPart(browser);
  await openBranch(browser, 'Parte (I)');
  await eventually(() => lockLine(browser), (line) => line === 'El texto publicado está protegido.', { message: 'the lock line of a published part' });
  assert.equal((await proseBlocks(browser)).some((block) => block.editable), false);
});

// P16, «Al rehacer un pasaje, Vivarium apunta el cambio con su fecha y su antes y ahora».
test('E73 · redoing a passage of a published part notes a revision with how it read and how it reads', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'stable', published: '2026-12-05' } });
  await openPart(browser);
  await page(browser, 'click', 'Editar igualmente', 'editor');
  await eventually(() => proseBlocks(browser), (blocks) => blocks.some((block) => block.editable), { message: 'the text is writable' });
  await page(browser, 'typeInsideBlock', 'El muelle', 'Ya ');
  const folder = path.join(space, WORK, 'notebook', 'revisions');
  const noted = () => (existsSync(folder) ? readdirSync(folder).filter((name) => name.endsWith('.md')).map((name) => readFileSync(path.join(folder, name), 'utf8')) : []);
  const [source] = await eventually(noted, (files) => files.some((file) => file.includes('x-vivarium-after:') && file.includes('Ya ')), { message: 'the revision noted', timeout: 20_000 });
  assert.match(source, /x-vivarium-before: /);
  assert.equal(fieldsOf(space).status, 'stable', 'what is published stays published');
});

async function openCalendar(browser) {
  await openView(browser, 'Calendario');
  await eventually(() => page(browser, 'find', 'Calendario', 'editor'), (matches) => matches.length > 0, { message: 'the Entregas view' });
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-calendar [data-date]'))), Boolean, { message: 'the month' });
}

/** What each day of the month holds, by how it is drawn: `{ '2026-12-05': ['pub'] }`. */
const days = (browser) => browser.execute(() => Object.fromEntries([...document.querySelectorAll('vv-calendar [data-date]')]
  .filter((cell) => cell.querySelector('.entry'))
  .map((cell) => [cell.dataset.date, [...cell.querySelectorAll('.entry')].map((entry) => entry.dataset.fill)])));

const detail = (browser) => browser.execute(() => document.querySelector('vv-calendar .vv-side')?.innerText.replace(/\s+/g, ' ').trim() ?? '');
const pressDay = (browser, date) => browser.execute((date) => document.querySelector(`vv-calendar [data-date="${date}"] .number`).click(), date);
// The month is drawn again after each change: the entry is pressed once it is on its day.
const pressEntry = (browser, date) => eventually(() => browser.execute((date) => {
  const entry = document.querySelector(`vv-calendar [data-date="${date}"] .entry`);
  entry?.click();
  return Boolean(entry);
}, date), Boolean, { message: `the entry of ${date}` });
const press = (browser, label) => eventually(() => browser.execute((label) => {
  const button = [...document.querySelectorAll('vv-calendar ki-button, vv-calendar button, vv-calendar ki-segment, vv-notices ki-button')].find((item) => item.textContent.replace(/\s+/g, ' ').trim() === label);
  (button?.localName === 'ki-segment' ? button.shadowRoot.querySelector('button') : button)?.click();
  return Boolean(button);
}, label), Boolean, { message: `«${label}»` });

test('calendar-1 · calendar-2 · E73 · each part is on its day, one press shows its detail without leaving, and «Abrir la parte» goes to it', async (t) => {
  const { space, browser } = await launch(t, { part1: { status: 'stable', published: '2026-12-05' }, part2: { status: 'scheduled', planned: DAY } });
  await openPart(browser);
  // E168: opening «Vistas» is remembered in the space; what is checked is that looking writes nothing after it.
  await openVistas(browser);
  const before = snapshot(space);
  await openCalendar(browser);
  const words = await page(browser, 'shownWords', 'editor');
  assert.ok(words.includes('Diciembre 2026'), `the month: ${words.join(' | ')}`);
  assert.deepEqual(await days(browser), { '2026-12-05': ['pub'], [DAY]: ['apr'] });
  await pressEntry(browser, DAY);
  const shown = await eventually(() => detail(browser), (text) => text.includes('En qué punto está'), { message: 'the detail at the right' });
  assert.ok(shown.includes('Aprobada') && shown.includes('Copiar para publicar') && !shown.includes('Programada'), shown);
  assert.ok(await browser.execute(() => Boolean(document.querySelector('vv-calendar [data-date]'))), 'the calendar stays');
  assert.equal(snapshotDiff(before, snapshot(space)), '', 'looking writes nothing');
  await press(browser, 'Abrir la parte');
  await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Parte (II)', { message: 'part 2 opens' });
});

test('E73 · a day changes by pressing the new one or writing it, and «Deshacer» puts back the same bytes; published ones do not move', async (t) => {
  const { space, browser } = await launch(t, { part1: { status: 'stable', published: '2026-12-05' }, part2: { status: 'scheduled', planned: DAY } });
  await openPart(browser);
  await openCalendar(browser);
  await pressEntry(browser, '2026-12-05');
  const published = await eventually(() => detail(browser), (text) => text.includes('En qué punto está'), { message: 'the published one' });
  assert.ok(!published.includes('Cambiar') && !published.includes('Quitar la fecha'), published);
  const original = bytes(space, PART_2);
  await pressEntry(browser, DAY);
  await press(browser, 'Cambiar');
  await pressDay(browser, '2026-12-22');
  await eventually(() => fieldsOf(space)['x-vivarium-planned'], (day) => day === '2026-12-22', { message: 'the new day' });
  await press(browser, 'Deshacer');
  await eventually(() => bytes(space, PART_2).equals(original), Boolean, { message: 'the same bytes' });
  await pressEntry(browser, DAY);
  await press(browser, 'Cambiar');
  await browser.execute(() => {
    const field = document.querySelector('vv-calendar vv-delivery-when input');
    field.value = '24';
    field.dispatchEvent(new Event('input', { bubbles: true }));
    field.closest('form').requestSubmit();
  });
  await eventually(() => fieldsOf(space)['x-vivarium-planned'], (day) => day === '2026-12-24', { message: 'the written day' });
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-calendar [data-date="2026-12-24"] .entry')) && !document.querySelector('vv-delivery-detail ki-button[disabled]')), Boolean, { message: 'the calendar read again' });
  await press(browser, 'Quitar la fecha');
  await eventually(() => fieldsOf(space)['x-vivarium-planned'], (day) => day === undefined, { message: 'no date' });
  assert.equal(fieldsOf(space).status, 'approved');
});

test('E73 · a day that was refused is tried again from its notice after she has gone back to the text', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'scheduled', planned: DAY } });
  await openPart(browser);
  await openCalendar(browser);
  await pressEntry(browser, DAY);
  await refuseNext(browser, 'change_deliveries');
  await press(browser, 'Cambiar');
  await pressDay(browser, '2026-12-22');
  const notice = () => browser.execute(() => document.querySelector('vv-notices')?.innerText ?? '');
  await eventually(notice, (words) => words.includes('Volver a intentarlo'), { message: 'the refusal, with the way to try again' });
  assert.equal(fieldsOf(space)['x-vivarium-planned'], DAY);
  await press(browser, 'Abrir la parte');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-calendar')?.checkVisibility())), (shown) => !shown, { message: 'the calendar is left' });
  await press(browser, 'Volver a intentarlo');
  await eventually(() => fieldsOf(space)['x-vivarium-planned'], (day) => day === '2026-12-22', { message: 'the new day' });
});

test('E73 · dragging a delivery to another day moves it, «Deshacer» brings it back, and a published one cannot be dragged', async (t) => {
  const { space, browser } = await launch(t, { part1: { status: 'stable', published: '2026-12-05' }, part2: { status: 'scheduled', planned: '2026-12-18' } });
  await openPart(browser);
  await openCalendar(browser);
  assert.equal(await browser.execute(() => document.querySelector('vv-calendar [data-date="2026-12-05"] .entry').getAttribute('draggable')), 'false');
  const original = bytes(space, PART_2);
  // WebDriver cannot drive a drag of the system: the page's own drag events carry the part to the day.
  const fire = (selector, type) => browser.execute((selector, type) => {
    document.querySelector(selector).dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: new DataTransfer() }));
  }, selector, type);
  const marks = () => browser.execute(() => ({
    held: [...document.querySelectorAll('vv-calendar [data-dragged]')].map((entry) => entry.closest('[data-date]').dataset.date),
    under: [...document.querySelectorAll('vv-calendar [data-moving]')].map((day) => day.dataset.date),
  }));
  const [entry, day] = ['[data-date="2026-12-18"] .entry', '[data-date="2026-12-22"]'];
  const nothing = { held: [], under: [] };
  await fire(entry, 'dragstart');
  await fire(`${day} .number`, 'dragover');
  await eventually(marks, (shown) => shown.held.join() === '2026-12-18' && shown.under.join() === '2026-12-22', { message: 'the part held and the day under it' });
  // A day that went by does not take it, nor does anything out of the month.
  for (const place of ['[data-date="2026-12-10"]', 'vv-calendar .vv-side']) {
    await fire(place, 'dragover');
    await eventually(marks, (shown) => shown.held.length === 1 && shown.under.length === 0, { message: `nothing marked over ${place}` });
    await fire(day, 'dragover');
    await eventually(marks, (shown) => shown.under.length === 1, { message: 'the day again' });
  }
  await fire(entry, 'dragend');
  await eventually(async () => JSON.stringify(await marks()), (shown) => shown === JSON.stringify(nothing), { message: 'left halfway, nothing stays marked' });
  assert.ok(bytes(space, PART_2).equals(original), 'left halfway, nothing moves');
  await fire(entry, 'dragstart');
  await fire(day, 'dragover');
  await fire(day, 'drop');
  assert.deepEqual(await marks(), nothing);
  await eventually(() => fieldsOf(space)['x-vivarium-planned'], (day) => day === '2026-12-22', { message: 'the day it was dropped on' });
  await press(browser, 'Deshacer');
  await eventually(() => bytes(space, PART_2).equals(original), Boolean, { message: 'Friday 18 again, byte for byte' });
});

test('E73 · a part that came out another day keeps that day: written as «ayer» or «10», and none after today', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'scheduled', planned: '2026-12-11' } });
  await openPart(browser);
  await openCalendar(browser);
  await pressEntry(browser, '2026-12-11');
  await press(browser, 'Ya está publicada');
  const said = () => browser.execute(() => document.querySelector('vv-delivery-published').innerText.replace(/\s+/g, ' ').trim());
  const change = () => browser.execute(() => document.querySelector('vv-delivery-published .vv-meta button').click());
  const write = (words) => browser.execute((words) => {
    const field = document.querySelector('vv-delivery-published vv-day-field input');
    field.value = words;
    field.dispatchEvent(new Event('input', { bubbles: true }));
  }, words);
  const offered = () => browser.execute(() => [...document.querySelectorAll('vv-delivery-published .vv-mi')].map((item) => item.textContent.trim()));
  assert.match(await said(), /Hoy, sábado 12 · Cambiar/);
  await change();
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-delivery-published vv-day-field input'))), Boolean, { message: 'the field of the day' });
  await write('mañana');
  assert.deepEqual(await offered(), [], 'a part does not come out tomorrow');
  await write('10');
  assert.deepEqual(await offered(), ['Jueves 10 de diciembre']);
  await write('ayer');
  assert.deepEqual(await offered(), ['Viernes 11 de diciembre']);
  await browser.execute(() => document.querySelector('vv-delivery-published vv-day-field form').requestSubmit());
  await eventually(said, (words) => words.includes('Viernes 11 de diciembre · Cambiar'), { message: 'the day she wrote' });
  await press(browser, 'Publicada');
  await eventually(() => fieldsOf(space)['x-vivarium-published'], (day) => day === '2026-12-11', { message: 'the day it came out' });
});

/** From now on the engine's clock says `now`: the app stayed open and the day went by. */
const nextDay = (browser, now) => browser.execute((seconds) => {
  const send = window.fetch;
  window.fetch = (address, options) => (String(address).split('/').pop() === 'clock_now'
    ? Promise.resolve(new Response(JSON.stringify(seconds), { headers: { 'content-type': 'application/json', 'Tauri-Response': 'ok' } }))
    : send(address, options));
}, Date.parse(now) / 1000);

test('E73 · left open past midnight, Entregas marks the new day, and a part that is out takes it', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'scheduled', planned: '2026-12-11' } });
  await openPart(browser);
  await openCalendar(browser);
  const today = () => browser.execute(() => document.querySelector('vv-calendar [data-today]')?.dataset.date);
  await eventually(today, (day) => day === '2026-12-12', { message: 'the day she opened it' });
  await pressEntry(browser, '2026-12-11');
  await press(browser, 'Ya está publicada');
  // Nothing told the window that the day went by.
  await nextDay(browser, '2026-12-13T10:00:00Z');
  await press(browser, 'Publicada');
  await eventually(() => fieldsOf(space)['x-vivarium-published'], (day) => day === '2026-12-13', { message: 'published today' });
  // Looked at again, the window says which day it is.
  await nextDay(browser, '2026-12-14T10:00:00Z');
  await browser.execute(() => window.dispatchEvent(new Event('focus')));
  await eventually(today, (day) => day === '2026-12-14', { message: 'the new day marked' });
});

test('E73 · a move that changes the order leaves the others on their days unless she says, and the arrows change the answer', async (t) => {
  const space = makeStateSpace({ part2: { status: 'scheduled', planned: '2026-12-15' } });
  t.after(() => removeSpace(space));
  const next = `${path.dirname(PART_2)}/part-3.md`;
  writeFileSync(path.join(space, next), '---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: 3\nx-vivarium-planned: "2026-12-17"\n---\n\nUna parte más.\n');
  const app = await launchApp(space, { env: ENV });
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await openCalendar(browser);
  const move = async (date) => {
    await pressEntry(browser, '2026-12-15');
    await press(browser, 'Cambiar');
    await pressDay(browser, date);
    await eventually(() => browser.execute(() => document.querySelector('vv-delivery-question [aria-checked="true"]')?.textContent.trim() ?? ''), (answer) => answer.startsWith('Mover solo esta'), { message: 'that part alone' });
  };
  await move('2026-12-22');
  assert.match(await detail(browser), /La otra se queda en el 17.*Mover las dos/);
  await browser.execute(() => document.querySelector('vv-delivery-question [aria-checked="true"]').dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true, cancelable: true })));
  await eventually(() => browser.execute(() => [document.activeElement.textContent.trim(), document.activeElement.getAttribute('aria-checked')].join(' ')), (shown) => /^Mover las dos.* true$/.test(shown), { message: 'the other answer, with the keyboard on it' });
  await press(browser, 'Mover');
  await eventually(() => [fieldsOf(space)['x-vivarium-planned'], fieldsOf(space, next)['x-vivarium-planned']].join(), (planned) => planned === '2026-12-22,2026-12-24', { message: 'both moved, with the same days between them' });
  await press(browser, 'Deshacer');
  await eventually(() => fieldsOf(space, next)['x-vivarium-planned'], (day) => day === '2026-12-17', { message: 'the order as it was' });
  await move('2026-12-20');
  await press(browser, 'Mover');
  await eventually(() => fieldsOf(space)['x-vivarium-planned'], (day) => day === '2026-12-20', { message: 'that part moved' });
  assert.equal(fieldsOf(space, next)['x-vivarium-planned'], '2026-12-17');
});

test('E47 · a part marked as published from Entregas settles what came from it, and «Deshacer» makes it a draft again', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'scheduled', planned: '2026-12-11' } });
  const root = path.join(space, WORK, 'roots/details/cordel.md');
  const source = '../../branches/ep3-harvest-festival/ch-05-iris/part-2.md';
  mkdirSync(path.dirname(root), { recursive: true });
  const draft = `---\ntype: Detail\ntitle: El cordel\nstatus: draft\nsources:\n  - resource: ${source}\n---\n\nUn cordel.[^1]\n\n[^1]: [Parte (II)](${source}), borrador\n`;
  writeFileSync(root, draft);
  await openPart(browser);
  await openCalendar(browser);
  await pressEntry(browser, '2026-12-11');
  await press(browser, 'Ya está publicada');
  await press(browser, 'Publicada');
  await eventually(() => readFileSync(root, 'utf8'), (text) => text.includes('status: stable') && !text.includes('borrador'), { message: 'the facts are firm' });
  await press(browser, 'Deshacer');
  await eventually(() => readFileSync(root, 'utf8'), (text) => text === draft, { message: 'the root as it was' });
  assert.equal(fieldsOf(space).status, 'scheduled');
});

test('calendar-1 · an approved part without a day is listed under «Sin fecha», and a free day takes it', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'approved' } });
  await openPart(browser);
  await openCalendar(browser);
  await eventually(() => detail(browser), (text) => text.includes('Sin fecha'), { message: 'the undated list' });
  await pressDay(browser, DAY);
  await eventually(() => detail(browser), (text) => text.includes('Poner aquí'), { message: 'the day' });
  await browser.execute(() => [...document.querySelectorAll('vv-calendar .put button')].find((item) => item.textContent.includes('(II)')).click());
  await eventually(() => fieldsOf(space)['x-vivarium-planned'], (day) => day === DAY, { message: 'the day given' });
});

test('calendar-3 · a month with nothing says so calmly', async (t) => {
  const { browser } = await launch(t, { part1: { status: 'draft' } });
  await openPart(browser);
  await openCalendar(browser);
  await eventually(() => page(browser, 'shownWords', 'editor'), (words) => words.includes('Este mes está libre') && words.includes('Pon fecha a una parte pulsando un día.'), { message: 'the calm empty state' });
});

test('E73 · in the smallest window nothing of the calendar goes out of its place: the legend, what each part is about and the form of one that is out', async (t) => {
  const space = makeStateSpace({ part2: { status: 'scheduled', planned: '2026-12-11' } });
  t.after(() => removeSpace(space));
  const about = 'Nora e Iris caminan por el muelle y ninguna dice lo que vio en la lonja.';
  writeFileSync(path.join(space, WORK, 'outline.md'), `---\ntype: Outline\n---\n\n## Episodio 3 · La fiesta\n\n**5 (II).** ${about}\n`);
  const app = await launchApp(space, { env: ENV });
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  await openCalendar(browser);
  await sizeViewport(browser, 960, 600);
  /** How far the pieces go past the right or the bottom of what holds them. */
  const past = (pieces, holder) => browser.execute((pieces, holder) => {
    const edge = document.querySelector(holder).getBoundingClientRect();
    const boxes = [...document.querySelectorAll(pieces)].map((piece) => piece.getBoundingClientRect());
    return Math.max(...boxes.map((box) => Math.max(box.right - edge.right, box.bottom - edge.bottom)));
  }, pieces, holder);
  await eventually(() => past('vv-calendar .legend-item', 'vv-calendar .months'), (points) => points <= 0, { message: 'the legend in its place' });
  await pressEntry(browser, '2026-12-11');
  await press(browser, 'Ya está publicada');
  await eventually(() => past('vv-delivery-published', 'vv-calendar .vv-side'), (points) => points <= 0, { message: 'the form on screen' });
  await press(browser, 'Lista');
  await eventually(() => browser.execute(() => document.querySelector('vv-calendar .list')?.textContent ?? ''), (text) => text.includes(about), { message: 'what each part is about' });
  await eventually(() => past('vv-calendar .row > *', 'vv-calendar .list'), (points) => points <= 0, { message: 'the rows of the list in their place' });
});

// calendar-4 (assumed): seven equal columns that use the width the view has.
test('calendar-4 · the month grid follows the width of the view in seven equal columns', async (t) => {
  const { browser } = await launch(t, { part2: { status: 'scheduled', planned: DAY } });
  await openPart(browser);
  await openCalendar(browser);
  const measure = () => browser.execute(() => {
    const week = document.querySelector('vv-calendar .week');
    return { grid: week.getBoundingClientRect().width, cells: [...week.children].map((cell) => Math.round(cell.getBoundingClientRect().width)) };
  });
  await sizeViewport(browser, 1100, 800);
  const narrow = await eventually(measure, (value) => value.cells.length === 7, { message: 'the grid' });
  await sizeViewport(browser, 1500, 800);
  const wide = await eventually(measure, (value) => value.grid > narrow.grid + 50, { message: 'the grid grew with the view' });
  for (const shown of [narrow, wide]) assert.ok(Math.max(...shown.cells) - Math.min(...shown.cells) <= 2, `seven equal columns: ${shown.cells}`);
});
