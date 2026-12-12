// gdd:canon-1 canon-2 canon-3 canon-4 canon-5 canon-6
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import {
  chooseFile, DOCUMENT, documents, fillField, hits, inCanon, lines, openCanon, press, transcript,
} from '../support/canon.mjs';
import { openRoot } from '../support/roots.mjs';
import { snapshot, snapshotDiff, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([file]) => !file.includes('/.vivarium/')));

test('canon-1 · a transcript is imported as a canon document, the original is kept as it came and nothing else changes', () => inCanon(async (browser, space) => {
  await openCanon(browser);
  const before = authorFiles(space);
  await chooseFile(browser, 'Cena en el faro.html', transcript(), 'text/html');
  await eventually(() => documents(browser), (names) => names.length === 2, { message: 'the imported document' });
  const added = snapshotDiff(before, authorFiles(space));
  assert.match(added, /added tidewater\/canon\/cena-en-el-faro\.md/);
  assert.match(added, /added tidewater\/canon\/originals\/cena-en-el-faro\.html/);
  assert.equal(added.split('\n').length, 2, 'only the document and its original are new');
  assert.deepEqual(readFileSync(path.join(space, 'tidewater/canon/originals/cena-en-el-faro.html')), transcript());
  const made = text(space, 'tidewater/canon/cena-en-el-faro.md');
  assert.match(made, /^type: canon$/m);
  assert.match(made, /\*\*NORA\*\*: Te dejé la llave en el muelle\. \^l0001/);
  assert.match(made, /\*\*IRIS\*\* → \*\*NORA\*\*: ¿Qué llave\? Yo no he visto ninguna\. \^l0002/);
  assert.match(made, /^La marea subía despacio y nadie contestó\. \^l0003$/m);
  assert.match(made, /^### Sección 2 \^s002$/m);
  const shown = await lines(browser);
  assert.equal(shown[2].who, 'Sin atribuir');
}));

test('canon-2 · the author asks who said what to whom and where, and each answer says where it is', () => inCanon(async (browser) => {
  await openCanon(browser);
  await fillField(browser, 'Quién lo dice', 'iris');
  await fillField(browser, 'A quién', 'NORA');
  await press(browser, 'Buscar');
  await eventually(() => hits(browser), (found) => found.length === 1, { message: 'the line Iris says to Nora' });
  const [hit] = await hits(browser);
  assert.equal(hit.who, 'IRIS → NORA');
  assert.match(hit.said, /Qué llave/);
  assert.equal(hit.where, 'La noche de las luces · Episodio 1');
  await press(browser, 'Quitar filtros');
  await fillField(browser, 'Dónde (episodio o escena)', 'seccion 2');
  await fillField(browser, 'Qué dice', 'BARCA');
  await press(browser, 'Buscar');
  await eventually(() => hits(browser), (found) => found.length === 1 && found[0].where.endsWith('Sección 2'), { message: 'the line in the second section' });
  await press(browser, 'Abrir en el documento');
  await eventually(() => lines(browser), (shown) => shown.length === 5, { message: 'the document with its lines' });
}));

test('canon-3 · correcting who speaks a line changes only that line', () => inCanon(async (browser, space) => {
  await openCanon(browser);
  await eventually(() => lines(browser), (shown) => shown.length === 5, { message: 'the open document' });
  const before = text(space, DOCUMENT);
  await browser.execute(() => [...document.querySelectorAll('vv-canon-reader .row')][2].querySelector('ki-button').shadowRoot.querySelector('button').click());
  await fillField(browser, 'Quién habla', 'Narradora');
  await fillField(browser, 'A quién habla', 'Iris');
  await press(browser, 'Guardar');
  await eventually(() => lines(browser), (shown) => shown[2].who === 'Narradora → Iris', { message: 'the corrected line' });
  const after = text(space, DOCUMENT);
  const changed = before.split('\n').flatMap((line, at) => (line === after.split('\n')[at] ? [] : [at]));
  assert.equal(changed.length, 1);
  assert.match(after, /^\*\*Narradora\*\* → \*\*Iris\*\*: La marea subía despacio y nadie contestó\. \^l0003$/m);
}));

test('canon-4 · the AI proposes who speaks the lines nobody marks and the author confirms one and leaves one aside', () => inCanon(async (browser, space, claude) => {
  await openCanon(browser);
  const before = text(space, DOCUMENT);
  await press(browser, 'Atribuir con la IA');
  await eventually(() => lines(browser), (shown) => shown[2]?.proposal?.includes('La IA propone: Narradora'), { message: 'the proposal beside its line', timeout: 30_000 });
  assert.equal(text(space, DOCUMENT), before, 'a proposal writes nothing in the document');
  assert.equal((await lines(browser)).filter((line) => line.proposal).length, 1, 'the line the document does not have is not kept');
  assert.equal(JSON.parse(claude.read('canon-read')).length, 5);
  await press(browser, 'Confirmar');
  await eventually(() => lines(browser), (shown) => shown[2].who === 'Narradora' && !shown[2].proposal, { message: 'the confirmed line' });
  assert.match(text(space, DOCUMENT), /^\*\*Narradora\*\*: La marea subía despacio y nadie contestó\. \^l0003$/m);
}, { review: 'canon-attribute' }));

test('canon-5 · a root links to its canon lines and the link opens Canon with them', () => inCanon(async (browser) => {
  await page(browser, 'click', 'Raíces', 'navigator');
  await eventually(() => page(browser, 'find', 'Nora Vance', 'navigator'), (found) => found.length > 0, { message: 'the roots' });
  await openRoot(browser, 'Nora Vance');
  await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-root-canon ki-button')].map((item) => item.textContent.trim())), (labels) => labels[0] === 'Canon · 3 líneas', { message: 'the root\'s canon link' });
  await browser.execute(() => document.querySelector('vv-root-canon ki-button').shadowRoot.querySelector('button').click());
  await eventually(() => hits(browser), (found) => found.length === 3, { message: 'the lines of Nora Vance' });
  assert.ok((await hits(browser)).every((hit) => hit.who.includes('NORA')));
}));
