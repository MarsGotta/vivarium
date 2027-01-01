// gdd:decisions-1 decisions-2 decisions-3 decisions-4 decisions-5 decisions-6 decisions-7 decisions-8
import assert from 'node:assert/strict';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { waitForText } from '../support/claude-review.mjs';
import { accept, pending, reopen, withClose } from '../support/cycle-close.mjs';
import { pressReview, waitForResult } from '../support/norm.mjs';
import {
  askForChanges, authorFiles, changeCount, decisionText, DECISION, FIRST, inDecisions, IRIS, listedPlaces, openDecision,
  OUTLINE, PART_1, PART_2, pressChange,
} from '../support/plot-decisions.mjs';
import { openEntry, pressWhenReady, writeDecision } from '../support/notebook.mjs';
import { editInput } from '../support/roots.mjs';
import { snapshotDiff, text } from '../support/space.mjs';
import { eventually, openBranch, page } from '../support/ui.mjs';

const read = (space, file) => readFileSync(path.join(space, file), 'utf8');
const cards = (browser) => browser.execute(() => [...document.querySelectorAll('vv-retired-cards .card')].map((card) => ({
  text: card.innerText.replace(/\s+/g, ' ').trim(),
  buttons: [...card.querySelectorAll('ki-button')].map((button) => button.textContent.trim()),
})));

async function check(browser) {
  await page(browser, 'click', 'Ramas', 'navigator');
  await openBranch(browser, 'Parte (II)');
  await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('El muelle olía a sal'), { message: 'part 2' });
  await pressReview(browser);
  await waitForResult(browser);
}

// Corrected for the owner's decision of 2026-12-12 (notebook-1): decisions are entries of the Cuaderno, not roots.
test('decisions-1 · the author creates a decision from the Cuaderno, as a file of the notebook with the six fields', () => inDecisions(async ({ browser, space }) => {
  const before = authorFiles(space);
  await page(browser, 'click', 'Cuaderno', 'navigator');
  await page(browser, 'click', 'Decisiones', 'navigator');
  // P16, board Decisiones: a new one is written at the top of the page, and its form is there to complete.
  await writeDecision(browser, 'La barca se hunde');
  const file = 'tidewater/notebook/decisions/la-barca-se-hunde.md';
  const source = await eventually(() => (existsSync(path.join(space, file)) ? text(space, file) : ''), Boolean, { message: 'the decision to be written' });
  assert.match(source, /^type: "?Decision"?$/m);
  assert.ok(source.includes('x-vivarium-date:') && source.includes('x-vivarium-state: decidida'));
  await openEntry(browser, 'La barca se hunde');
  const shown = await eventually(() => browser.execute(() => document.querySelector('main')?.innerText ?? ''), (words) => words.includes('Frases retiradas'), { message: 'the fields' });
  for (const label of ['Fecha', 'Quién lo decidió', 'Lo que vale ahora', 'Lo que sustituyó', 'Frases retiradas', 'Estado']) assert.ok(shown.includes(label), label);
  const after = authorFiles(space);
  delete after[file];
  for (const folder of ['tidewater/notebook/', 'tidewater/notebook/decisions/']) delete after[folder];
  assert.equal(snapshotDiff(before, after), '', 'no other file changed');
}));

test('decisions-2 · Comprobar says where the part still tells the old version and changes nothing', () => inDecisions(async ({ browser, space }) => {
  const before = authorFiles(space);
  await check(browser);
  const found = await eventually(() => cards(browser), (list) => list.length === 1, { message: 'the card of the decision' });
  assert.match(found[0].text, /«Iris esperaba con Nora, sin decir nada\.»/);
  assert.match(found[0].text, /Nora espera sola/);
  assert.match(found[0].text, /2026-12-10/);
  assert.match(found[0].text, /Ahora: Nora espera sola en el muelle\./);
  assert.match(found[0].text, /Párrafo 5/);
  assert.deepEqual(found[0].buttons, ['Ver la decisión']);
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
  await page(browser, 'click', 'Ver la decisión', null);
  await eventually(() => decisionText(browser), (shown) => shown.includes('Dónde sigue contándose lo anterior'), { message: "the decision's page" });
}));

test('decisions-3 · a decision that was retired is not watched', () => inDecisions(async ({ browser, space }) => {
  const file = path.join(space, DECISION);
  writeFileSync(file, read(space, DECISION).replace('x-vivarium-state: decidida', 'x-vivarium-state: retirada'));
  await check(browser);
  assert.deepEqual(await cards(browser), []);
}));

test('decisions-4 · the decision lists every place that still tells the old version and browsing writes nothing', () => inDecisions(async ({ browser, space }) => {
  const before = authorFiles(space);
  await openDecision(browser);
  assert.match(await decisionText(browser), /Hay 4 lugares que siguen contando lo anterior\./);
  const places = await listedPlaces(browser);
  assert.deepEqual(places.map((place) => place.name), ['5 (I)', '5 (II)', 'Escaleta', 'Iris']);
  assert.deepEqual(places.map((place) => place.published), [true, false, false, false]);
  assert.match(places[1].quotes[0], /«Iris esperaba con Nora, sin decir nada\.» · Párrafo 5/);
  assert.match(places[2].quotes[0], /«Las dos esperaban juntas\.»/);
  assert.ok(places.every((place) => place.name !== 'Nora espera sola'));
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
}));

test('decisions-4 · a place of the decision opens at the paragraph that tells the retired phrase, with that sentence marked', () => inDecisions(async ({ browser, space }) => {
  const before = authorFiles(space);
  await openDecision(browser);
  await browser.execute(() => [...document.querySelectorAll('vv-root-decision .place')]
    .find((place) => place.querySelector('.place-name').textContent.includes('5 (II)')).querySelector('.quote-link').click());
  await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('El muelle olía a sal'), { message: 'part 2 open' });
  const marked = await eventually(() => browser.execute(() => window.getSelection()?.toString() ?? ''), (text) => text.length > 0, { message: 'the sentence marked' });
  assert.equal(marked, FIRST, 'the retired sentence is selected, where it is told');
  assert.equal(snapshotDiff(before, authorFiles(space)), '', 'opening writes nothing');
}));

test('decisions-5, decisions-6, decisions-7 · the changes are proposed apart and decided one by one', () => inDecisions(async ({ browser, space, claude }) => {
  const before = authorFiles(space);
  await openDecision(browser);
  await askForChanges(browser);
  await eventually(() => changeCount(browser), (count) => count === 4, { message: 'four proposed changes', timeout: 30_000 });
  assert.match(await decisionText(browser), /0 aceptados de 4/);
  assert.equal(snapshotDiff(before, authorFiles(space)), '', 'a proposal writes nothing');
  assert.deepEqual(JSON.parse(claude.read('refused')), [true, true, true, true]);
  assert.deepEqual(JSON.parse(claude.read('proposed')), [true, true, true, true]);
  // decisions-7: the run read the decision with its phrases and the places that still tell it.
  const read_ = JSON.parse(claude.read('decisions'));
  const plot = read_.plotDecisions.find((item) => item.name === 'Nora espera sola');
  assert.deepEqual(plot.retiredPhrases, ['Iris esperaba con Nora', 'esperaban juntas']);
  assert.equal(plot.state, 'decided');
  assert.equal(plot.stillToldIn, 4);
  assert.deepEqual(read_.retiredPhrases, ['Iris esperaba con Nora', 'esperaban juntas']);

  await pressChange(browser, 'Aceptar', 'Nora esperaba sola, sin decir nada.');
  await eventually(() => decisionText(browser), (shown) => shown.includes('1 aceptados de 4'), { message: 'the first acceptance' });
  assert.match(read(space, PART_2), /\nNora esperaba sola, sin decir nada\.\n/);
  assert.ok(!read(space, PART_2).includes(FIRST));
  const rest = authorFiles(space);
  for (const file of [PART_1, OUTLINE, IRIS]) assert.equal(rest[file], before[file], `${file} waits`);
  assert.match(await decisionText(browser), /Hay 3 lugares que siguen contando lo anterior\./);

  await pressChange(browser, 'Rechazar', 'Nora espera sola.');
  await pressChange(browser, 'Rechazar', 'Nora espera sola.');
  await eventually(() => decisionText(browser), (shown) => shown.includes('Rechazada'), { message: 'the rejection' });
  assert.equal(authorFiles(space)[OUTLINE], before[OUTLINE]);
  await pressChange(browser, 'Aceptar', 'Nora espera sola hasta que sale el ferry.');
  await eventually(() => decisionText(browser), (shown) => shown.includes('2 aceptados de 4'), { message: 'the second acceptance' });
  assert.match(read(space, IRIS), /Iris no sube al muelle: Nora espera sola hasta que sale el ferry\./);
  assert.match(read(space, IRIS), /verified:/);
  assert.equal(authorFiles(space)[PART_1], before[PART_1]);
  const journal = read(space, 'tidewater/.vivarium/decisions.jsonl');
  assert.equal(journal.split('\n').filter((line) => line.includes('"acceptClose"')).length, 2);
  assert.equal(journal.split('\n').filter((line) => line.includes('"rejectClose"')).length, 1);
  // decisions-6: what no longer tells the old version leaves Comprobar.
  await check(browser);
  assert.deepEqual(await cards(browser), []);
}));

test('decisions-5 · «Parar» stops the proposing and leaves the decision at rest, with nothing written', () => inDecisions(async ({ browser, space }) => {
  const before = authorFiles(space);
  await openDecision(browser);
  await askForChanges(browser);
  const stop = () => browser.execute(() => {
    const button = document.querySelector('vv-root-decision vv-thinking ki-button.stop');
    button?.click();
    return Boolean(button);
  });
  await eventually(stop, Boolean, { message: '«Parar» beside the line of the wait' });
  await eventually(() => browser.execute(() => document.querySelector('vv-root-decision vv-thinking') === null), Boolean, { message: 'the wait ended' });
  await eventually(() => browser.execute(() => document.querySelector('vv-root-decision .propose ki-button')?.disabled === false), Boolean, { message: 'the changes can be asked for again' });
  assert.doesNotMatch(await decisionText(browser), /No se ha podido|no ha podido/i, 'stopping is not a failure');
  assert.equal(await changeCount(browser), 0);
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
}, { review: 'propagate-hold' }));

test('decisions-8 · the close proposes a decision as a new notebook entry and writes it only when accepted', () => withClose({ prepublished: true, review: 'close-decision' }, async ({ browser, space, claude }) => {
  await reopen(browser);
  await waitForText(browser, '0 de 3 aceptadas');
  assert.deepEqual(JSON.parse(claude.read('decision')), [true, true]);
  const made = 'tidewater/notebook/decisions/la-barca-se-hunde.md';
  assert.ok(!existsSync(path.join(space, made)), 'a proposal makes no file');
  assert.equal(pending(space).filter((proposal) => proposal.target === 'notebook/decisions/la-barca-se-hunde.md').length, 1);
  await waitForText(browser, 'La barca se hunde en el episodio 2.');
  await accept(browser, 'La barca se hunde');
  await waitForText(browser, '1 de 3 aceptadas');
  const source = read(space, made);
  assert.match(source, /type: "?Decision"?/);
  assert.match(source, /la barca a flote/);
  assert.match(source, /x-vivarium-state: decidida/);
  assert.match(source, /verified:/);
}));
