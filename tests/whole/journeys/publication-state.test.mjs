// gdd:pubstate-1 … pubstate-11, calendar-1 … calendar-4 — One publication state in each part's own front
// matter: approved, scheduled with a day, published with a day; what shows it; the calendar; and the lock.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { HEADER_DATE, openPart } from '../support/appearance.mjs';
import { deliveryLine } from '../support/library-entry.mjs';
import { assertSameBytes } from '../support/bytes.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { PART_2 } from '../support/paths.mjs';
import {
  DAY, DECISIONS, NOW, PART_1, decisions, enterDay, fieldsOf, lockLine, makeStateSpace, pressState, proseBlocks, withState,
} from '../support/publication.mjs';
import { dismissCycleClose, openDialogFromTitleBar, pressConfirm } from '../support/publish.mjs';
import { bytes, removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { closeWork, eventually, openBranch, page, waitForLibrary, openView, pageOnce } from '../support/ui.mjs';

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
  await pressState(browser, 'Aprobar…');
  await eventually(() => page(browser, 'find', 'Aprobar', 'dialog'), (matches) => matches.length > 0);
  await page(browser, 'click', 'Aprobar', 'dialog');
  await eventually(() => page(browser, 'find', 'Aprobada', 'editor'), (matches) => matches.length === 1, { message: 'the badge' });
  assert.equal(fieldsOf(space).status, 'approved');
  assertSameBytes(bytes(space, PART_2), withState(original, 'approved'), 'only the status line changed');
  // Only the part's front matter changes in the author's files; the history of the part says no second reading was made.
  assert.deepEqual(snapshotDiff(before, snapshot(space)).split('\n').filter((line) => !line.includes('.vivarium')), [`changed ${PART_2}`]);
  assert.deepEqual(decisions(space).filter((line) => line.kind === 'secondReading').map((line) => line.reason), ['noModel']);
  assert.equal((await row(browser, 'Parte (II)')).status, 'aprobada');
});

test('pubstate-2 · scheduling an approved part gives it its day in the same front matter', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'approved' } });
  const original = bytes(space, PART_2);
  await openPart(browser);
  await pressState(browser, 'Programar…');
  await enterDay(browser, DAY);
  await page(browser, 'click', 'Programar', 'dialog');
  await eventually(() => page(browser, 'find', 'Prevista sáb 19 dic', 'editor'), (matches) => matches.length === 1, { message: 'the planned day', timeout: 30_000 });
  const fields = fieldsOf(space);
  assert.equal(fields.status, 'scheduled');
  assert.equal(fields['x-vivarium-planned'], DAY);
  assertSameBytes(bytes(space, PART_2), withState(original, 'scheduled', { planned: DAY }), 'only the status and the day changed');
  assert.equal((await page(browser, 'find', 'Programada', 'editor')).length, 1);
  assert.equal((await row(browser, 'Parte (II)')).status, 'programada');
});

test('pubstate-3 · clearing the day of a scheduled part makes it approved again', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'scheduled', planned: DAY } });
  await openPart(browser);
  await page(browser, 'click', HEADER_DATE.replace('vie 12 dic', 'sáb 19 dic'), 'editor');
  await eventually(() => page(browser, 'find', 'Quitar fecha', 'dialog'), (matches) => matches.length > 0);
  await page(browser, 'click', 'Quitar fecha', 'dialog');
  await eventually(() => page(browser, 'find', 'Sin fecha', 'editor'), (matches) => matches.length === 1);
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
  for (const label of ['Aprobar…', 'Programar…', 'Cambiar la programación…']) {
    assert.equal((await page(browser, 'find', label, null)).length, 0, `no «${label}» for a published part`);
  }
  assert.equal((await row(browser, 'Parte (II)')).status, 'publicada');
});

test('pubstate-5 · going back to a draft makes the text writable again', async (t) => {
  const { space, browser } = await launch(t, { part2: { status: 'approved' } });
  await openPart(browser);
  assert.equal((await proseBlocks(browser)).some((block) => block.editable), false, 'approved text cannot be typed into');
  await pressState(browser, 'Programar…');
  await eventually(() => page(browser, 'find', 'Volver a borrador', 'dialog'), (matches) => matches.length > 0);
  await page(browser, 'click', 'Volver a borrador', 'dialog');
  await eventually(() => proseBlocks(browser), (blocks) => blocks.some((block) => block.editable), { message: 'the text is writable' });
  assert.equal(fieldsOf(space).status, 'draft');
  assert.equal(await lockLine(browser), null);
});

test('pubstate-6 · the navigator and the library read the same scheduled state', async (t) => {
  const { browser } = await launch(t, { part2: { status: 'scheduled', planned: DAY } });
  await openPart(browser);
  assert.equal((await row(browser, 'Parte (II)')).status, 'programada');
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

test('pubstate-9 and pubstate-10 · unlocking is recorded first, lets the author edit, and the lock returns on leaving', async (t) => {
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
  assert.equal(fieldsOf(space).status, 'approved', 'the state stays as it was');
  await openBranch(browser, 'Parte (I)');
  await openBranch(browser, 'Parte (II)');
  await eventually(() => lockLine(browser), (line) => line === 'El texto aprobado está protegido.', { message: 'the lock comes back' });
});

test('pubstate-11 · a published part is locked too', async (t) => {
  const { browser } = await launch(t, { part1: { status: 'stable', published: '2026-12-05' } });
  await openPart(browser);
  await openBranch(browser, 'Parte (I)');
  await eventually(() => lockLine(browser), (line) => line === 'El texto publicado está protegido.', { message: 'the lock line of a published part' });
  assert.equal((await proseBlocks(browser)).some((block) => block.editable), false);
});

async function openCalendar(browser) {
  await openView(browser, 'Calendario');
  await eventually(() => page(browser, 'find', 'Entregas', 'editor'), (matches) => matches.length > 0, { message: 'the Entregas view' });
}

/** What each day of the calendar holds: `{ '2026-12-05': ['La verja · Publicada'] }`. */
async function days(browser) {
  return browser.execute(() => Object.fromEntries([...document.querySelectorAll('vv-calendar [data-date]')]
    .filter((cell) => cell.querySelector('.entry'))
    .map((cell) => [cell.dataset.date, [...cell.querySelectorAll('.entry')].map((entry) => entry.textContent.replace(/\s+/g, ' ').trim())])));
}

test('calendar-1 and calendar-2 · each part is on its day in its state, and choosing one opens it', async (t) => {
  const { space, browser } = await launch(t, { part1: { status: 'stable', published: '2026-12-05' }, part2: { status: 'scheduled', planned: DAY } });
  const before = snapshot(space);
  await openPart(browser);
  await openCalendar(browser);
  const words = await page(browser, 'shownWords', 'editor');
  assert.ok(words.includes('diciembre 2026'), `the month: ${words.join(' | ')}`);
  const placed = await days(browser);
  assert.deepEqual(Object.keys(placed), ['2026-12-05', '2026-12-19']);
  assert.match(placed['2026-12-05'][0], /Publicada$/);
  assert.match(placed['2026-12-19'][0], /Programada$/);
  assert.equal(snapshotDiff(before, snapshot(space)), '', 'looking at the calendar writes nothing');
  await pageOnce(browser, 'click', 'Abrir Capítulo 5 · Parte (II)', 'editor').catch(async () => {
    const [label] = placed['2026-12-19'][0].split(' Programada');
    await page(browser, 'click', `Abrir ${label}`, 'editor');
  });
  await eventually(() => page(browser, 'editor'), (editor) => editor.title === 'Parte (II)', { message: 'part 2 opens' });
  assert.equal((await page(browser, 'find', 'Entregas', 'editor')).length, 0, 'the calendar closed');
});

test('calendar-1 · an approved part without a day is listed under "Sin fecha" and a draft is not on the calendar', async (t) => {
  const { browser } = await launch(t, { part2: { status: 'approved' } });
  await openPart(browser);
  await openCalendar(browser);
  const words = await page(browser, 'shownWords', 'editor');
  assert.ok(words.includes('Sin fecha'), `the undated list: ${words.join(' | ')}`);
  assert.ok(words.includes('Aprobada'));
  assert.equal(words.filter((word) => word === 'Borrador').length, 0);
});

test('calendar-3 · a work with nothing approved says so calmly', async (t) => {
  const { browser } = await launch(t, { part1: { status: 'draft' } });
  await openPart(browser);
  await openCalendar(browser);
  await eventually(() => page(browser, 'shownWords', 'editor'), (words) => words.includes('Aún no hay partes aprobadas, programadas ni publicadas.'), { message: 'the calm empty state' });
});

// calendar-4 (assumed): the grid uses the width the view has, with seven equal columns, up to a readable maximum.
test('calendar-4 · the month grid follows the width of the view in seven equal columns', async (t) => {
  const { browser } = await launch(t, { part2: { status: 'scheduled', planned: DAY } });
  await openPart(browser);
  await openCalendar(browser);
  const measure = () => browser.execute(() => {
    const view = { width: document.querySelector('vv-calendar .scroll').clientWidth };
    const grid = document.querySelector('vv-calendar .grid').getBoundingClientRect();
    const cells = [...document.querySelector('vv-calendar .row:not(.heads)').children].map((cell) => Math.round(cell.getBoundingClientRect().width));
    const measure = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--vv-calendar-measure'));
    return { view: view.width, grid: grid.width, cells, measure };
  });
  await sizeViewport(browser, 1100, 800);
  const narrow = await eventually(measure, (value) => value.cells.length === 7, { message: 'the grid' });
  await sizeViewport(browser, 1500, 800);
  const wide = await eventually(measure, (value) => value.view > narrow.view + 200, { message: 'the wider view' });
  for (const shown of [narrow, wide]) {
    assert.ok(Math.abs(shown.grid - Math.min(shown.view - 80, shown.measure)) <= 2, `the grid fills the view: ${JSON.stringify(shown)}`);
    assert.ok(Math.max(...shown.cells) - Math.min(...shown.cells) <= 2, `seven equal columns: ${shown.cells}`);
  }
  assert.ok(wide.grid > narrow.grid + 100, `the grid grew with the view: ${narrow.grid} then ${wide.grid}`);
});
