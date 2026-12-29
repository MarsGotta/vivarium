// gdd:timeline-9 threads-1 threads-2 threads-3 timeline-1 timeline-2 timeline-3 timeline-4 timeline-5 timeline-6 timeline-7
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { gridNames, openMetrics } from '../support/metrics.mjs';
import { launchApp } from '../support/app.mjs';
import { editInput, openRootView } from '../support/roots.mjs';
import { makeSpace, removeSpace, snapshot, snapshotDiff, text, giveViews } from '../support/space.mjs';
import {
  chooseChapter, detail, DISPUTA, dragEvent, EPISODE, eventNames, EVENTS, inTimeline, openTimeline, partIds, partXs, PARTS, pick,
  pressInCard, pressOnEvent, threads, toldIn,
} from '../support/timeline.mjs';
import { eventually, openWork, page, openView } from '../support/ui.mjs';
import { pointAt, press } from '../support/views.mjs';

// The space's own `.vivarium/` is not the author's: it keeps, among others, that «Vistas» stands open (E168).
const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([file]) => !/(^|\/)\.vivarium\//.test(file)));

test('threads-1 · a thread is a root of the kit: the author creates it and the metrics list the planted ones that have not returned', () => inTimeline(async (browser, space) => {
  await page(browser, 'click', 'Raíces', 'navigator');
  await eventually(() => page(browser, 'find', 'Añadir raíz o grupo', 'navigator'), (hits) => hits.length > 0, { message: 'the roots tab' });
  await page(browser, 'click', 'Añadir raíz o grupo', 'navigator');
  await page(browser, 'click', 'Hilo', 'navigator');
  await eventually(() => page(browser, 'find', 'Nombre de la raíz', 'editor'), (hits) => hits.length > 0, { message: 'the new thread name field' });
  await editInput(browser, 'input[aria-label="Nombre de la raíz"]', 'La carta sin abrir', true);
  const file = 'tidewater/roots/threads/la-carta-sin-abrir.md';
  const source = await eventually(() => {
    try { return text(space, file); } catch (error) { if (error.code !== 'ENOENT') throw error; return ''; }
  }, Boolean, { message: 'the thread to be written in the kit folder' });
  assert.match(source, /^type: "?Thread"?$/m);
  // E134: born in the new format, so none of the old keys is written.
  for (const key of ['x-vivarium-opened', 'x-vivarium-planted', 'x-vivarium-closes', 'x-vivarium-state']) assert.ok(!source.includes(`${key}:`), key);
  await openRootView(browser, 'La carta sin abrir');
  await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('Añadir una propiedad'), { message: 'the page of the new thread' });
  // E72, Metricas.dc.html: the planted card gives way to the grid, where a thread the text names has its row.
  await openMetrics(browser);
  await eventually(() => gridNames(browser), (names) => names.includes('Las promesas rotas') && !names.includes('La carta sin abrir'), { message: 'the thread in the grid' });
}));

test('threads-2 and threads-3 · an open thread waits and runs on, a closed one ends where it is last named', () => inTimeline(async (browser) => {
  await openTimeline(browser);
  const spans = await threads(browser);
  const open = spans.find((span) => span.label.startsWith('Las promesas rotas'));
  const closed = spans.find((span) => span.label.startsWith('El pacto del faro'));
  assert.equal(open.state, 'open');
  assert.match(open.label, /Abierto, sin volver a aparecer/);
  assert.equal(open.closing, false);
  assert.equal(closed.state, 'closed');
  assert.match(closed.label, /Cerrado/);
  assert.equal(closed.closing, true);
  const xs = await partXs(browser);
  assert.equal(closed.from, xs[0], 'it is planted in the first part that names it');
  assert.equal(closed.to, xs[4], 'it ends in the last part that names it');
  assert.equal(open.from, xs[0]);
  assert.ok(open.to > xs[4], 'an open thread runs on to the end of the telling');
  await browser.execute(() => [...document.querySelectorAll('vv-timeline .vv-thread button')].find((button) => button.textContent.includes('Las promesas rotas')).click());
  const card = await eventually(() => detail(browser), Boolean, { message: 'the thread card' });
  assert.match(card.text, /hilo/i);
  assert.match(card.text, /Abierto, sin volver a aparecer/);
  assert.match(card.text, /Plantado en Parte \(I\)/);
  assert.match(card.text, /Abre: Lo que Nora esperaba de Iris/);
  assert.match(card.text, /Debería cerrarse: Una conversación en el muelle/);
}));

test('timeline-1 and timeline-2 · events come in story order, the parts in telling order, and a line joins each to the parts that tell it', () => inTimeline(async (browser) => {
  await openTimeline(browser);
  assert.deepEqual(await eventNames(browser), EVENTS);
  assert.deepEqual(await partIds(browser), PARTS);
  const told = await toldIn(browser);
  assert.deepEqual(told, { 'El naufragio': [0, 4], 'La tormenta': [0, 1], 'La verbena': [4], 'La disputa': [1] });
  // A flashback: the earliest event is told again after the latest one is.
  assert.ok(told['El naufragio'].at(-1) >= told['La verbena'][0]);
  const when = await browser.execute(() => [...document.querySelectorAll('vv-timeline .vv-event')].map((event) => event.querySelector('.when').textContent.trim()));
  assert.deepEqual(when, ['otoño del año 1', 'invierno del año 2', 'primavera del año 3, día 3 · noche', 'Sin fecha']);
}));

test('timeline-2 · each event links to its root and to the parts that mention it', () => inTimeline(async (browser) => {
  await openTimeline(browser);
  await pick(browser, 'La tormenta');
  const card = await eventually(() => detail(browser), Boolean, { message: 'the event card' });
  assert.match(card.text, /Cuándo: invierno del año 2/);
  assert.deepEqual(card.buttons.filter((label) => label.includes('·')), ['Episodio 3 · Capítulo 4 · Parte (I)', 'Episodio 3 · Capítulo 4 · Parte (II) · borrador']);
  await pressInCard(browser, 'Episodio 3 · Capítulo 4 · Parte (II)');
  await eventually(() => page(browser, 'shownText', 'titleBar'), (title) => title.includes('Parte (II)'), { message: 'the part to open' });
  assert.equal(await browser.execute(() => document.querySelector('vv-timeline')), null, 'the timeline gives way to the part');
  await openTimeline(browser);
  await pick(browser, 'La tormenta');
  await eventually(() => detail(browser), Boolean, { message: 'the event card again' });
  await pressInCard(browser, 'Abrir raíz');
  await openRootView(browser, 'La tormenta');
}));

test('timeline-2 · an episode whose «Cuándo» says no day gets a dashed band, placed by order after its dated neighbour', () => inTimeline(async (browser, space) => {
  // Chapter 4 says its day; chapter 5 says none, so its parts are placed by order and the axis marks them as undated.
  const dated = path.join(space, EPISODE, 'ch-04-faro/branch.md');
  writeFileSync(dated, `${text(space, `${EPISODE}/ch-04-faro/branch.md`)}\n**Cuándo.** El sábado 28 de noviembre de 1998.\n`);
  await openView(browser, 'Cronología', { days: true });
  const bands = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-timeline-days .ep')].map((band) => ({ left: parseFloat(band.style.left), undated: band.classList.contains('undated') }))), (found) => found.length === 2, { message: 'a dated and an undated band' });
  const [first, second] = bands;
  assert.equal(first.undated, false);
  assert.equal(second.undated, true);
  assert.deepEqual(await pointAt(browser, 'vv-timeline-days .ep.undated'), { title: 'Capítulo 5', body: '', foot: 'sin fecha, colocado por orden' });
  assert.ok(second.left > first.left, 'the undated band comes after the dated one, by order');
}));

test('timeline-2 · a telling too long to name each part draws them as short pills that fit the centre without sideways scrolling', () => inTimeline(async (browser, space) => {
  for (let order = 4; order <= 24; order += 1) {
    writeFileSync(path.join(space, EPISODE, `ch-05-iris/part-${order}.md`), `---\ntype: Branch\nx-vivarium-level: part\nstatus: draft\nx-vivarium-order: ${order}\n---\n\nUna parte más.\n`);
  }
  await openTimeline(browser);
  const drawn = await eventually(() => browser.execute(() => {
    const scroll = document.querySelector('vv-timeline-canvas .scroll');
    return { parts: document.querySelectorAll('vv-timeline .vv-part button').length, compact: document.querySelectorAll('vv-timeline .vv-part button.compact').length, over: scroll.scrollWidth - scroll.clientWidth, pager: !document.querySelector('vv-timeline-canvas .pager').hidden };
  }), (found) => found.parts === 26, { message: 'every part drawn' });
  assert.equal(drawn.compact, 26, 'the parts are short pills');
  assert.ok(drawn.over <= 1, `nothing scrolls sideways (${drawn.over} px over)`);
  assert.equal(drawn.pager, false, 'no arrows to page sideways');
  const named = await browser.execute(() => [...document.querySelectorAll('vv-timeline .vv-part button')].every((button) => button.getAttribute('aria-label')));
  assert.ok(named, 'each short pill keeps its name for the screen reader');
  assert.ok((await pointAt(browser, 'vv-timeline .vv-part button')).title.length > 0, 'and says it when it is pointed at');
}));

test('timeline-4 · an event the words do not place is arranged by keyboard or by dragging, and only its own file gains one line', () => inTimeline(async (browser, space) => {
  await openTimeline(browser);
  const before = authorFiles(space);
  const original = text(space, DISPUTA);
  // The words place La tormenta: nothing moves it.
  await pressOnEvent(browser, 'La tormenta', 'ArrowRight');
  assert.deepEqual(await eventNames(browser), EVENTS);
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
  await pressOnEvent(browser, 'La disputa', 'ArrowLeft');
  await eventually(() => eventNames(browser), (names) => names.join() === ['El naufragio', 'La tormenta', 'La disputa', 'La verbena'].join(), { message: 'the dispute to sit before the party' });
  const arranged = text(space, DISPUTA);
  assert.match(arranged, /^x-vivarium-story-order: -?\d+$/m);
  assert.equal(arranged.replace(/^x-vivarium-story-order: -?\d+\n/m, ''), original, 'every other byte of the file stays');
  assert.equal(snapshotDiff(before, authorFiles(space)), `changed ${DISPUTA}`);
  const orderAfterKey = arranged.match(/x-vivarium-story-order: (-?\d+)/)[1];
  // Dragging it far to the left puts it first.
  await dragEvent(browser, 'La disputa', -2000);
  await eventually(() => eventNames(browser), (names) => names[0] === 'La disputa', { message: 'the dispute to be dragged first' });
  assert.notEqual(text(space, DISPUTA).match(/x-vivarium-story-order: (-?\d+)/)[1], orderAfterKey);
  assert.equal(text(space, DISPUTA).replace(/^x-vivarium-story-order: -?\d+\n/m, ''), original);
  // The words win once they read: the author writes a time and the arranged order is not used.
  writeFileSync(path.join(space, DISPUTA), text(space, DISPUTA).replace('hace mucho, antes de todo', 'primavera del año 3, día 4'));
  await eventually(() => eventNames(browser), (names) => names.at(-1) === 'La disputa', { message: 'the written time to place the dispute' });
}));

test('timeline-5 and timeline-6 · a chapter keeps only what is told in it, and drafts are drawn apart from published parts', () => inTimeline(async (browser) => {
  await openTimeline(browser);
  const drafts = await browser.execute(() => [...document.querySelectorAll('vv-timeline .vv-part button')].map((button) => button.classList.contains('draft')));
  assert.deepEqual(drafts, [false, true, false, true, true]);
  await chooseChapter(browser, 'Capítulo 4');
  await eventually(() => eventNames(browser), (names) => names.length === 3, { message: 'the events of chapter 4' });
  assert.deepEqual(await eventNames(browser), ['El naufragio', 'La tormenta', 'La disputa']);
  assert.deepEqual(await partIds(browser), PARTS.slice(0, 2));
  assert.equal(await browser.execute(() => document.querySelectorAll('vv-timeline .vv-event button.arrangeable').length), 0, 'a chapter does not arrange');
  await chooseChapter(browser, 'Capítulo 5');
  await eventually(() => eventNames(browser), (names) => names.length === 2, { message: 'the events of chapter 5' });
  assert.deepEqual(await eventNames(browser), ['El naufragio', 'La verbena']);
  assert.deepEqual(await partIds(browser), PARTS.slice(2));
  const spans = await threads(browser);
  assert.ok(spans.some((span) => span.label.startsWith('El pacto del faro')), 'the closed thread reaches into the chapter');
}));

test('timeline-7 · opening the timeline, browsing its chapters and picking events leaves every author file alone', () => inTimeline(async (browser, space) => {
  const before = authorFiles(space);
  await openTimeline(browser);
  await pick(browser, 'El naufragio');
  await chooseChapter(browser, 'Capítulo 4');
  await eventually(() => eventNames(browser), (names) => names.includes('La disputa'), { message: 'the chapter 4 events' });
  await pick(browser, 'La disputa');
  await eventually(() => detail(browser), Boolean, { message: 'the card' });
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
}));

test('timeline-10 · one click on a part of the chronology shows its detail at the right, and only «Abrir la parte» or a double click leaves the view', () => inTimeline(async (browser) => {
  await openTimeline(browser);
  await press(browser, 'vv-timeline .vv-part button', 'Capítulo 4 · Parte (I)');
  const card = await eventually(() => detail(browser), Boolean, { message: 'the detail of the part' });
  assert.match(card.text, /Se cuenta El naufragio, La tormenta/);
  assert.match(card.text, /Se planta El pacto del faro/);
  assert.deepEqual(card.buttons, ['Abrir la parte']);
  await pressInCard(browser, 'Abrir la parte');
  await eventually(() => page(browser, 'shownText', 'titleBar'), (title) => title.includes('Parte (I)'), { message: 'the part to open' });
  await page(browser, 'click', 'Atrás', 'titleBar');
  await eventually(() => detail(browser), (now) => now?.text === card.text, { message: 'the chronology as it was left, with the part chosen' });
  await press(browser, 'vv-timeline .vv-part button', 'Capítulo 4 · Parte (II)', 2);
  await eventually(() => page(browser, 'shownText', 'titleBar'), (title) => title.includes('Parte (II)'), { message: 'the part to open with a double click' });
}));

test('timeline-9 · with no in-story dates yet, Cronología says what it will show and how to fill it, and opens the current part', async () => {
  const space = makeSpace();
  // E161: Cronología is offered only while something has a date, so the empty note is reached by taking the last one
  // away with the view open.
  giveViews(space);
  let app;
  try {
    app = await launchApp(space);
    const { browser } = app;
    await openWork(browser);
    await openView(browser, 'Cronología');
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-timeline'))), Boolean, { message: 'the view' });
    const dated = path.join(space, 'tidewater/roots/places/faro-viejo.md');
    writeFileSync(dated, text(space, 'tidewater/roots/places/faro-viejo.md').replace('values: [{ value: en otoño }]', 'values: []'));
    const before = authorFiles(space);
    const note = await eventually(() => browser.execute(() => document.querySelector('vv-timeline .story-empty')?.innerText ?? null), Boolean, { message: 'the story track note' });
    assert.match(note, /Aún no hay fechas dentro de la historia/);
    assert.match(note, /escena/);
    assert.match(note, /«Cuándo»/);
    assert.match(note, /con tus palabras/);
    await browser.execute(() => [...document.querySelectorAll('vv-timeline .story-empty ki-button')].find((button) => button.textContent.includes('Abrir las escenas de la parte actual')).click());
    await eventually(() => browser.execute(() => !document.querySelector('vv-timeline') && Boolean(document.querySelector('.tiptap'))), Boolean, { message: 'the part opened' });
    assert.equal(snapshotDiff(before, authorFiles(space)), '');
  } finally {
    await app?.close();
    removeSpace(space);
  }
});
