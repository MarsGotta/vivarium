// gdd:notebook-1 notebook-2 notebook-3 notebook-4 notebook-5
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { waitForResult, pressComprobar } from '../support/norm.mjs';
import { authorFiles, choose, pressWhenReady, startEntry, DECISION, inNotebook, LEGACY, mainText, openEntry, openNotebook, WORK } from '../support/notebook.mjs';
import { editInput } from '../support/roots.mjs';
import { snapshotDiff, text } from '../support/space.mjs';
import { eventually, openBranch, page } from '../support/ui.mjs';

test('notebook-1 · the Cuaderno opens after the documents and shows decisions, revisions and who knows what, and browsing writes nothing', () => inNotebook(async ({ browser, space }) => {
  const before = authorFiles(space);
  const rows = await browser.execute(() => [...document.querySelectorAll('vv-navigator-documents [data-document]')].map((row) => row.getAttribute('data-document')));
  assert.equal(rows.at(-1), 'notebook', 'the Cuaderno is the last of the fixed documents');
  const shown = await openNotebook(browser);
  for (const heading of ['Decisiones', 'Revisiones', 'Quién sabe qué']) assert.ok(shown.includes(heading), heading);
  for (const entry of ['Nora ya no cuenta barcas', 'El faro se apaga', 'Parte (I) rehecha por densidad', 'Iris no sabe de las cartas', 'Las cartas']) assert.ok(shown.includes(entry), entry);
  assert.match(shown, /Lo saben: Nora/);
  await openEntry(browser, 'Nora ya no cuenta barcas');
  const decision = await mainText(browser);
  for (const label of ['Lo que vale ahora', 'Lo que sustituyó', 'Frases retiradas', 'Fecha', 'Estado']) assert.ok(decision.includes(label), label);
  const chips = await browser.execute(() => [...document.querySelectorAll('vv-notebook-entry [data-phrase]')].map((chip) => chip.textContent.trim()));
  assert.deepEqual(chips, ['contaba las barcas amarradas']);
  const values = await browser.execute(() => [...document.querySelectorAll('vv-notebook-entry input, vv-notebook-entry textarea')].map((field) => field.value));
  assert.ok(values.includes('2026-12-11') && values.includes('Nora mira el mar.') && values.includes('Nora contaba las barcas.'));
  await eventually(() => mainText(browser), (words) => words.includes('Dónde sigue contándose lo anterior') && /Parte \(II\)/.test(words), { message: 'where the phrase is still told' });
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
}));

test('notebook-2 · a new revision linked to a part is a file under notebook/revisions and opens the part', () => inNotebook(async ({ browser, space }) => {
  await openNotebook(browser);
  await startEntry(browser, 'revision');
  await eventually(() => page(browser, 'find', 'Título de la entrada', 'editor'), (hits) => hits.length > 0, { message: 'the new entry form' });
  await editInput(browser, 'vv-notebook-new-entry input', '7 (II) rehecha por densidad');
  await choose(browser, 'Parte a la que se refiere', 'branches/ep3-harvest-festival/ch-05-iris/part-2.md');
  await pressWhenReady(browser, 'Crear');
  const file = `${WORK}/notebook/revisions/7-ii-rehecha-por-densidad.md`;
  const source = await eventually(() => (existsSync(path.join(space, file)) ? text(space, file) : ''), Boolean, { message: 'the revision to be written' });
  assert.match(source, /^type: "?Revision"?$/m);
  assert.match(source, /x-vivarium-about: "branches\/ep3-harvest-festival\/ch-05-iris\/part-2\.md"/);
  assert.match(source, /x-vivarium-date: "\d{4}-\d{2}-\d{2}"/);
  await eventually(() => page(browser, 'find', 'Abrir la parte', 'editor'), (hits) => hits.length > 0, { message: 'the link to the part' });
  await page(browser, 'click', 'Abrir la parte', 'editor');
  await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('El muelle olía a sal'), { message: 'part 2 open' });
}));

test('notebook-3 · decisions are not roots: the list of Raíces and the table of metrics leave them out', () => inNotebook(async ({ browser }) => {
  await page(browser, 'click', 'Raíces', 'navigator');
  const words = await eventually(() => page(browser, 'shownWords', 'navigator'), (list) => list.includes('Nora'), { message: 'the roots' });
  for (const decision of ['Nora ya no cuenta barcas', 'El faro se apaga', 'Decisiones', 'Decisión']) assert.ok(!words.some((word) => word.includes(decision)), decision);
  assert.ok(words.some((word) => word.includes('Las cartas')), 'a secret is still a root');
  await page(browser, 'click', 'Métricas', 'titleBar');
  const metrics = await eventually(() => browser.execute(() => document.querySelector('vv-metrics-pane')?.innerText ?? ''), (shown) => shown.includes('Menciones por nombre y alias') && shown.includes('Nora'), { message: 'the metrics with the roots' });
  assert.ok(!metrics.includes('El faro se apaga') && !metrics.includes('Decisión'));
  assert.ok(metrics.includes('Nora'));
}));

test('notebook-4 · Comprobar warns about a retired phrase of a notebook decision and of a decision kept as a root, and changes nothing', () => inNotebook(async ({ browser, space }) => {
  const before = authorFiles(space);
  await page(browser, 'click', 'Ramas', 'navigator');
  await openBranch(browser, 'Parte (II)');
  await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('El muelle olía a sal'), { message: 'part 2' });
  await pressComprobar(browser);
  await waitForResult(browser);
  const cards = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-retired-cards .card')].map((card) => card.innerText.replace(/\s+/g, ' ').trim())), (list) => list.length === 1, { message: 'the card of the notebook decision' });
  assert.match(cards[0], /Nora ya no cuenta barcas/);
  assert.match(cards[0], /Ahora: Nora mira el mar\./);
  assert.equal(snapshotDiff(before, authorFiles(space)), '');
  await page(browser, 'click', 'Ver la decisión', null);
  await eventually(() => mainText(browser), (shown) => shown.includes('Lo que vale ahora'), { message: 'its entry in the Cuaderno' });
  const values = await browser.execute(() => [...document.querySelectorAll('vv-notebook-entry textarea')].map((field) => field.value));
  assert.ok(values.includes('Nora mira el mar.'));
  assert.ok(existsSync(path.join(space, LEGACY)), 'the decision kept as a root has not moved');
}));

test('notebook-5 · editing a decision saves it in its own file and keeps what the author did not touch', () => inNotebook(async ({ browser, space }) => {
  await openNotebook(browser);
  await openEntry(browser, 'Nora ya no cuenta barcas');
  await editInput(browser, 'vv-notebook-phrases input', 'cuenta las barcas');
  await browser.execute(() => document.querySelector('vv-notebook-phrases form').requestSubmit());
  await eventually(() => browser.execute(() => document.querySelectorAll('vv-notebook-entry [data-phrase]').length), (count) => count === 2, { message: 'the second chip' });
  await pressWhenReady(browser, 'Guardar');
  const source = await eventually(() => text(space, DECISION), (saved) => saved.includes('cuenta las barcas'), { message: 'the phrase saved' });
  assert.match(source, /  - "contaba las barcas amarradas"/);
  assert.match(source, /x-vivarium-state: decidida/);
  assert.equal(readFileSync(path.join(space, DECISION), 'utf8'), source);
}));
