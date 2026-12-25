// gdd:unknown-names-1, unknown-names-2, unknown-names-3, unknown-names-4, unknown-names-5
import assert from 'node:assert/strict';
import path from 'node:path';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { IGNORED, languageApp, languageSpace, openPart } from '../support/language.mjs';
import { pressReview, waitForResult } from '../support/norm.mjs';
import { eventually, page } from '../support/ui.mjs';

const IRIS = 'tidewater/roots/characters/iris-calloway.md';
const CARD = '«Ris» parece el nombre de una raíz, pero no lo es.';
const BODY = '—Me quedo, Ris.\n\nIris sonrió.\n';

const cardWords = (browser) => browser.execute(() => [...document.querySelectorAll('vv-unknown-name-card')].map((card) => ({
  text: card.querySelector('span')?.textContent.replace(/\s+/g, ' ').trim(),
  buttons: [...card.querySelectorAll('ki-button')].map((button) => button.textContent.trim()),
})));

async function withCard(t) {
  const space = languageSpace(t, BODY);
  const { browser, ...app } = await languageApp(t, space);
  await openPart(browser, 'Ris');
  await pressReview(browser);
  await waitForResult(browser);
  const cards = await eventually(() => cardWords(browser), (list) => list.length > 0, { message: 'the unknown-name card' });
  return { space, browser, app, cards };
}

test('unknown-names-1 · a nickname that abbreviates a root name gets a card with three choices and a dashed mark in the text', async (t) => {
  const shown = await withCard(t);
  const { cards } = shown;
  assert.deepEqual(cards, [{ text: CARD, buttons: ['Alias de Iris', 'Nueva raíz', 'Ignorar'] }]);
  // The artboard marks the word in the text with a dashed underline; it is a decoration, so the text is as written.
  const { browser } = shown;
  const marked = await browser.execute(() => [...document.querySelectorAll('.vv-prose .vv-unknown-name')].map((node) => [node.textContent, getComputedStyle(node).textDecorationStyle]));
  assert.deepEqual(marked, [['Ris', 'dashed']]);
  assert.ok((await browser.execute(() => document.querySelector('.vv-prose').textContent)).includes('—Me quedo, Ris.'));
});

test('unknown-names-2 · «Alias de Iris» adds the alias to the root file through the store and the card leaves', async (t) => {
  const { space, browser } = await withCard(t);
  const before = readFileSync(path.join(space, IRIS), 'utf8');
  await page(browser, 'click', 'Alias de Iris');
  await eventually(() => cardWords(browser), (list) => list.length === 0, { message: 'the card leaving' });
  const after = await eventually(() => readFileSync(path.join(space, IRIS), 'utf8'), (text) => text !== before, { message: 'the root file gaining the alias' });
  assert.equal(after, before.replace('  - La vigía\n', '  - La vigía\n  - "Ris"\n'));
});

test('unknown-names-3 · «Ignorar» keeps the name away for this work, and a new check shows no card', async (t) => {
  const { space, browser } = await withCard(t);
  await page(browser, 'click', 'Ignorar');
  await eventually(() => cardWords(browser), (list) => list.length === 0, { message: 'the card leaving' });
  await eventually(() => JSON.parse(readFileSync(path.join(space, IGNORED), 'utf8')).names, (names) => names.includes('Ris'));
  // pressReview closes the panel and opens it again, which checks the part anew.
  await pressReview(browser);
  await waitForResult(browser);
  assert.deepEqual(await cardWords(browser), []);
});

test('unknown-names-4 · «Nueva raíz» offers the types and opens the new-root form with the word as its name', async (t) => {
  const { space, browser } = await withCard(t);
  await page(browser, 'click', 'Nueva raíz');
  await page(browser, 'click', 'Personaje');
  const name = await eventually(() => browser.execute(() => document.querySelector('main h1 input')?.value), Boolean, { message: 'the new root form' });
  assert.equal(name, 'Ris');
  assert.ok(!readFileSync(path.join(space, IRIS), 'utf8').includes('Ris'), 'nothing is written before the form is confirmed');
});

test('unknown-names-5 · a part that names only declared roots shows no card', async (t) => {
  const space = languageSpace(t, 'Iris dijo que sí. Nora sonrió.\n');
  const { browser } = await languageApp(t, space);
  await openPart(browser, 'Iris dijo');
  await pressReview(browser);
  await waitForResult(browser);
  assert.deepEqual(await cardWords(browser), []);
});
