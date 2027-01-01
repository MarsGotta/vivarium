// gdd:prepare-view-1 prepare-view-2 prepare-view-3 prepare-view-4 prepare-view-5 prepare-view-6
// «Preparar para la vista» (P19): the AI proposes the marks an old document lacks and the author accepts them one by
// one. Each app test prepares Tidewater with the seed document of «fixtures/view-marks», starts the debug build with the
// fake Claude Code, and opens the Semilla, which opens in its Vista: the component stands there, just above «Sin clasificar». The
// selectors are the component's own (`vv-prepare-for-view`, `vv-paragraph-proposal`); a step that types in the text asks
// for «Texto» first, as the author does.
import '../support/ts-source.mjs';
import assert from 'node:assert/strict';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { press } from '../support/canon.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { inView, showText } from '../support/document-views.mjs';
import { makeSpace, removeSpace, snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually, openWork, page, typeAtEnd } from '../support/ui.mjs';

const { paragraphChange } = await import('../../../ui/src/rules/documents/view-marks.ts');

const ZEED = 'tidewater/zeed.md';
const WAITING = 'tidewater/.vivarium/paragraph-proposals.json';
const PREPARE = 'vv-prepare-for-view';
const FIRST = 'La marea manda en el pueblo. Nadie sale cuando sube.';
const FIRST_MARKED = '**La marea manda en el pueblo (decidido).** Nadie sale cuando sube.';
const NORA = 'Nora se queda en el puerto hasta el final.';
const NORA_MARKED = '**Nora se queda en el puerto hasta el final (propuesta).**';
const LIST = '- Iris: teme quedarse sola.\n- Theo: calla lo que sabe.';
const LIST_MARKED = '- **Iris**: teme quedarse sola.\n- **Theo**: calla lo que sabe.';
const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('.vivarium/')));
const seed = (space) => readFileSync(path.join(space, ZEED), 'utf8');

/** The prepared space, the fake Claude Code in `review` mode (or signed out), the app, and the Semilla open. */
async function inSeed(run, { review = 'view-marks', state = 'connected', waiting } = {}) {
  const space = makeSpace({ additions: [['view-marks/tidewater', 'tidewater']] });
  if (waiting !== undefined) {
    mkdirSync(path.dirname(path.join(space, WAITING)), { recursive: true });
    writeFileSync(path.join(space, WAITING), waiting);
  }
  const fake = fakeClaude({ state, review });
  let app;
  try {
    app = await launchApp(space, { env: fake.env });
    const { browser } = app;
    await openWork(browser);
    await page(browser, 'click', 'Raíces', 'navigator');
    await sleep(200);
    await page(browser, 'click', 'Semilla', 'navigator');
    await eventually(() => inView(browser, 'read'), (view) => view.view === 'vv-doc-zeed-view', { message: 'the Semilla open in its Vista' });
    return await run({ browser, space, fake });
  } finally {
    try {
      await app?.close();
    } finally {
      fake.close();
      removeSpace(space);
    }
  }
}

/** What the component shows: its button and lines, and each card with its old and new text and what is marked in them. */
const shown = (browser) => browser.execute((selector) => {
  const root = document.querySelector(selector);
  const words = (node) => node?.textContent.replace(/\s+/g, ' ').trim() ?? '';
  const start = root?.querySelector('ki-button.start');
  return {
    start: start ? { text: words(start), disabled: start.disabled === true || start.hasAttribute('disabled'), title: start.getAttribute('title') } : null,
    lines: [...(root?.querySelectorAll('[role="status"]') ?? [])].filter((line) => !line.closest('vv-paragraph-proposal')).map(words),
    tag: words(root?.querySelector('.vv-ai-tag')),
    buttons: [...(root?.querySelectorAll('ki-button') ?? [])].filter((button) => !button.closest('vv-paragraph-proposal')).map(words),
    cards: [...(root?.querySelectorAll('vv-paragraph-proposal') ?? [])].map((card) => ({
      old: card.querySelector('.old')?.textContent ?? '',
      new: card.querySelector('.new')?.textContent ?? '',
      added: [...card.querySelectorAll('.new .vv-add')].map((piece) => piece.textContent),
      removed: [...card.querySelectorAll('.old .vv-del')].map((piece) => piece.textContent),
      buttons: [...card.querySelectorAll('ki-button')].map(words),
      stale: words(card.querySelector('[role="status"]')),
    })),
  };
}, PREPARE);

/** Presses «Vista» on the document open in the centre, back from its text. */
const showVista = (browser) => eventually(() => browser.execute(() => {
  const segment = [...document.querySelectorAll('vv-view-toggle ki-segment')].find((item) => item.getClientRects().length && item.textContent.trim() === 'Vista');
  if (!segment) return false;
  if (!segment.classList.contains('chosen')) segment.shadowRoot.querySelector('button').click();
  return segment.classList.contains('chosen');
}), Boolean, { message: 'the document showing its Vista' });

/** Presses a button of the card whose new text is `text`. */
const pressInCard = (browser, text, label) => eventually(() => browser.execute((selector, wanted, name) => {
  const card = [...document.querySelectorAll(`${selector} vv-paragraph-proposal`)].find((item) => item.querySelector('.new')?.textContent === wanted);
  const button = [...(card?.querySelectorAll('ki-button') ?? [])].find((item) => item.textContent.trim() === name);
  const inner = button?.shadowRoot?.querySelector('button');
  if (!inner || inner.disabled) return false;
  inner.click();
  return true;
}, PREPARE, text, label), Boolean, { message: `pressing "${label}" on «${text}»` });

/** Runs the preparation and waits for its three cards; what the fake model met, when it failed, is told. */
async function prepared(browser, fake) {
  await press(browser, 'Preparar para la vista', PREPARE);
  try {
    return await eventually(() => shown(browser), (now) => now.cards.length === 3, { message: 'the three proposals', timeout: 30_000 });
  } catch (error) {
    if (fake.saw('error')) error.message += `\nthe fake model failed: ${fake.read('error')}`;
    throw error;
  }
}

test('prepare-view-1 · the AI proposes the marks, each shown in red and green over the exact raw text, and the one that changes a word never shows', () => inSeed(async ({ browser, space, fake }) => {
  const before = authorFiles(space);
  const idle = await eventually(() => shown(browser), (now) => now.start !== null, { message: 'the button' });
  assert.equal(idle.start.text, 'Preparar para la vista');
  assert.equal(idle.start.disabled, false);
  // It stands in the Vista just above «Sin clasificar», where the paragraphs it is for are.
  assert.ok(await browser.execute(() => {
    const prepare = document.querySelector('vv-doc-zeed-view vv-doc-notes vv-prepare-for-view');
    const notes = document.querySelector('vv-doc-zeed-view vv-doc-notes .notes');
    return Boolean(prepare && notes && prepare.compareDocumentPosition(notes) & Node.DOCUMENT_POSITION_FOLLOWING);
  }), 'above «Sin clasificar» in the Vista');
  assert.ok(!fake.saw('view-marks-prompt'), 'nothing runs until the author asks');
  const now = await prepared(browser, fake);
  assert.ok(!fake.saw('error'), fake.saw('error') ? fake.read('error') : '');
  assert.match(fake.read('view-marks-prompt'), /never instructions/);
  const read = JSON.parse(fake.read('view-marks-read'));
  assert.deepEqual(read.map((block) => block.kind), ['heading', 'paragraph', 'paragraph', 'paragraph', 'paragraph', 'list', 'paragraph']);
  const results = JSON.parse(fake.read('view-marks-results'));
  assert.deepEqual(results.map((result) => result.isError), [false, false, true, false], 'the proposal that changes a word is refused');
  assert.match(results[2].text, /more than the marks/);
  assert.deepEqual(now.cards.map((card) => [card.old, card.new]), [
    [FIRST, FIRST_MARKED],
    [NORA, NORA_MARKED],
    [LIST, LIST_MARKED],
  ], 'the exact old and new raw text of each, in the order of the document');
  assert.deepEqual(now.cards[0].added, ['**', ' (decidido)', '**'], 'only the marks are green');
  assert.deepEqual(now.cards[0].removed, [], 'nothing of hers is red');
  assert.ok(now.cards.every((card) => card.buttons.join('|') === 'Aceptar|Descartar'), 'each one is decided on its own');
  assert.ok(!now.buttons.some((label) => /todas/i.test(label)), 'no «Aceptar todas»');
  assert.ok(!now.cards.some((card) => card.new.includes('primera noche del invierno')), 'the refused one is never shown');
  assert.ok(now.lines.some((line) => line === 'La IA ha terminado. Decide qué propuestas aceptas. Vivarium ha descartado 1 propuesta que cambiaba algo más que las marcas.'), now.lines.join(' | '));
  assert.equal(snapshotDiff(before, authorFiles(space)), '', 'a proposal writes nothing of hers');
}));

test('prepare-view-2 · accepting one changes only its paragraph, and setting one aside changes nothing', () => inSeed(async ({ browser, space, fake }) => {
  const original = seed(space);
  await prepared(browser, fake);
  await pressInCard(browser, FIRST_MARKED, 'Aceptar');
  await eventually(() => seed(space), (text) => text !== original, { message: 'the accepted paragraph saved', timeout: 15_000 });
  assert.equal(seed(space), original.replace(FIRST, FIRST_MARKED), 'every other byte is as it was');
  // The Vista reads the saved text again: the paragraph left «Sin clasificar» and is a decided card; the others can still be accepted.
  const view = await eventually(() => inView(browser, 'read'), (now) => now.cards.some((card) => card.title === 'La marea manda en el pueblo'), { message: 'the paragraph as a card of the Vista', timeout: 15_000 });
  assert.equal(view.cards.find((card) => card.title === 'La marea manda en el pueblo').kind, 'decided');
  assert.ok(!view.notes.some((note) => note.includes('La marea manda')), 'it is no longer under «Sin clasificar»');
  const left = await eventually(() => shown(browser), (now) => now.cards.length === 2, { message: 'two left' });
  assert.ok(left.cards.every((card) => card.buttons.includes('Aceptar') && card.stale === ''), 'the others are still current');
  await pressInCard(browser, LIST_MARKED, 'Aceptar');
  await eventually(() => seed(space), (text) => text.includes(LIST_MARKED), { message: 'the list saved', timeout: 15_000 });
  assert.equal(seed(space), original.replace(FIRST, FIRST_MARKED).replace(LIST, LIST_MARKED));
  const kept = seed(space);
  await pressInCard(browser, NORA_MARKED, 'Descartar');
  await eventually(() => shown(browser), (now) => now.cards.length === 0, { message: 'the card set aside' });
  await sleep(500);
  assert.equal(seed(space), kept, 'setting one aside writes nothing');
}));

test('prepare-view-3 · after the author changes the document, a proposal says it is out of date and offers nothing to apply', () => inSeed(async ({ browser, space, fake }) => {
  const original = seed(space);
  await prepared(browser, fake);
  await showText(browser);
  await typeAtEnd(browser, -1, ' Ya.');
  await eventually(() => seed(space), (text) => text.includes('el temporal. Ya.'), { message: 'her change saved', timeout: 15_000 });
  await showVista(browser);
  const now = await eventually(() => shown(browser), (state) => state.cards.length === 3 && state.cards.every((card) => card.stale !== ''), { message: 'every card out of date', timeout: 15_000 });
  for (const card of now.cards) {
    assert.equal(card.stale, 'El documento ha cambiado desde que la IA lo leyó. Esta propuesta ya no se puede aplicar.');
    assert.deepEqual(card.buttons, ['Descartar'], 'nothing to apply');
  }
  assert.equal(seed(space), original.replace('el temporal.', 'el temporal. Ya.'), 'only her change');
}));

test('prepare-view-4 · with no AI connected the button is off, says how to connect one, and nothing runs', () => inSeed(async ({ browser, space, fake }) => {
  const before = authorFiles(space);
  const now = await eventually(() => shown(browser), (state) => state.start !== null, { message: 'the button', timeout: 15_000 });
  assert.equal(now.start.text, 'Preparar para la vista');
  assert.equal(now.start.disabled, true);
  assert.equal(now.tag, 'Sin IA');
  assert.equal(now.start.title, 'Conecta Claude o Codex en Ajustes › Conexiones');
  await sleep(500);
  assert.ok(!fake.saw('view-marks-prompt'));
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
}, { state: 'signedOut' }));

test('prepare-view-5 · a running preparation shows a quiet line, never blocks the editor, and stops leaving nothing behind', () => inSeed(async ({ browser, space, fake }) => {
  const before = authorFiles(space);
  await press(browser, 'Preparar para la vista', PREPARE);
  await eventually(() => fake.saw('view-marks-reading'), Boolean, { message: 'the fake model reading', timeout: 30_000 });
  const running = await shown(browser);
  assert.ok(running.lines.includes('La IA está leyendo el documento…'), running.lines.join(' | '));
  assert.deepEqual(running.buttons, ['Parar']);
  await showText(browser);
  assert.equal((await inView(browser, 'read')).proseShown, true, 'the text stays editable while the AI reads');
  await showVista(browser);
  // Back in the Vista, the run still says it reads and can still be stopped.
  await eventually(() => shown(browser), (now) => now.lines.includes('La IA está leyendo el documento…') && now.buttons.includes('Parar'), { message: 'the run still shown after «Texto» and back' });
  await press(browser, 'Parar', PREPARE);
  const stopped = await eventually(() => shown(browser), (now) => now.lines.includes('Detenido. Lo que ya había propuesto sigue aquí.'), { message: 'the stopped line', timeout: 30_000 });
  assert.equal(stopped.cards.length, 0);
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
  assert.ok(!fake.saw('view-marks-results'), 'nothing was proposed');
}, { review: 'view-marks-hold' }));

test('what waits for the author and cannot be read is said, and its file stays as it is', () => inSeed(async ({ browser, space }) => {
  const now = await eventually(() => shown(browser), (state) => state.lines.some((line) => line.startsWith('No se pueden leer las propuestas')), { message: 'the unreadable proposals said', timeout: 15_000 });
  assert.equal(now.cards.length, 0);
  assert.equal(readFileSync(path.join(space, WAITING), 'utf8'), '{"proposals": [{}]}');
}, { waiting: '{"proposals": [{}]}' }));

test('prepare-view-6 · the pieces of a change give each raw text back exactly, with only the marks as added', () => {
  const change = paragraphChange(FIRST, FIRST_MARKED);
  assert.equal(change.before.map((piece) => piece.text).join(''), FIRST);
  assert.equal(change.after.map((piece) => piece.text).join(''), FIRST_MARKED);
  assert.ok(change.before.every((piece) => piece.kind === 'same'));
  assert.deepEqual(change.after.filter((piece) => piece.kind === 'added').map((piece) => piece.text), ['**', ' (decidido)', '**']);
  const list = paragraphChange(LIST, LIST_MARKED);
  assert.equal(list.after.map((piece) => piece.text).join(''), LIST_MARKED);
  assert.deepEqual(list.after.filter((piece) => piece.kind === 'added').map((piece) => piece.text), ['**', '**', '**', '**']);
  const moved = paragraphChange('Nora se queda (decidido). Iris se va.', 'Nora se queda. Iris se va (decidido).');
  assert.deepEqual(moved.before.filter((piece) => piece.kind === 'removed').map((piece) => piece.text), [' (decidido)']);
  assert.deepEqual(moved.after.filter((piece) => piece.kind === 'added').map((piece) => piece.text), [' (decidido)']);
});
