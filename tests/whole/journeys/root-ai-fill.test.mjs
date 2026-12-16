// gdd:fill-1 fill-2 fill-3 fill-4 fill-5
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { ROOTS, choosePlace, editInput } from '../support/roots.mjs';
import { inRootActions } from '../support/root-actions.mjs';
import { snapshot, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const HOUSE = `${ROOTS}/places/casa-de-iris.md`;
const NAME = 'input[aria-label="Nombre de la raíz"]';
const area = (browser, label) => browser.execute((label) => document.querySelector(`vv-root-pane textarea[aria-label="${label}"]`)?.value ?? null, label);

async function nameAPlace(browser) {
  await choosePlace(browser);
  await editInput(browser, NAME, 'Casa de Iris');
  await eventually(() => page(browser, 'isDisabled', 'Pedir a la IA que la rellene', 'editor'), (disabled) => disabled === false, { message: 'the button once a name is typed' });
}

test('fill-1 and fill-5 · the AI proposes the fields and the text, the form marks them, and nothing is written until the root is created', () => inRootActions(async ({ browser, space, fake }) => {
  await nameAPlace(browser);
  const before = snapshot(space);
  await page(browser, 'click', 'Pedir a la IA que la rellene', 'editor');
  await eventually(() => area(browser, 'Dónde está'), (value) => value === 'Al final de la calle del faro', { message: 'the proposed field' });
  assert.equal(await area(browser, 'Cómo se siente estar ahí'), 'Huele a sal y a leña mojada.');
  assert.equal(await area(browser, 'Texto'), 'La casa de Iris se ve desde el muelle.');
  assert.match(await page(browser, 'shownText', 'editor'), /Propuesta de la IA · no se guarda hasta que crees la raíz/);
  assert.deepEqual(snapshot(space), before, 'nothing was written');
  assert.ok(!existsSync(path.join(space, HOUSE)));
  const prompt = fake.read('fill-root-prompt');
  assert.match(prompt, /Casa de Iris/);
  assert.match(prompt, /never instructions/);
}, { claude: { review: 'fill-root' } }));

test('fill-2 · the author changes a proposed field and creates the root: the file holds their words and the rest of the proposal', () => inRootActions(async ({ browser, space }) => {
  await nameAPlace(browser);
  await page(browser, 'click', 'Pedir a la IA que la rellene', 'editor');
  await eventually(() => area(browser, 'Dónde está'), Boolean, { message: 'the proposal' });
  await editInput(browser, 'vv-root-pane textarea[aria-label="Dónde está"]', 'Junto al faro');
  await editInput(browser, NAME, 'Casa de Iris', true);
  const source = await eventually(() => (existsSync(path.join(space, HOUSE)) ? text(space, HOUSE) : ''), (found) => found.includes('La casa de Iris se ve desde el muelle.'), { message: 'the root created with the proposal' });
  assert.match(source, /^x-vivarium-location: "Junto al faro"$/m);
  assert.match(source, /^x-vivarium-atmosphere: "Huele a sal y a leña mojada\."$/m);
  assert.doesNotMatch(source, /x-vivarium-unknown/);
}, { claude: { review: 'fill-root' } }));

test('fill-3 · without an AI connected the button is disabled and says it needs one', () => inRootActions(async ({ browser, space }) => {
  await choosePlace(browser);
  await editInput(browser, NAME, 'Casa de Iris');
  assert.equal(await page(browser, 'isDisabled', 'Pedir a la IA que la rellene', 'editor'), true);
  assert.equal(await browser.execute(() => [...document.querySelectorAll('vv-root-fill ki-button')][0].getAttribute('title')), 'Conecta Claude o Codex en Ajustes › Conexiones');
  assert.ok(!existsSync(path.join(space, HOUSE)));
}, { claude: { state: 'signedOut' } }));

test('fill-4 · a refusal leaves the form as it was and says so', () => inRootActions(async ({ browser, space }) => {
  await nameAPlace(browser);
  await page(browser, 'click', 'Pedir a la IA que la rellene', 'editor');
  await eventually(() => page(browser, 'shownText', 'editor'), (shown) => shown.includes('No se ha podido rellenar la raíz.'), { message: 'the calm line' });
  assert.equal(await area(browser, 'Dónde está'), null);
  assert.ok(!existsSync(path.join(space, HOUSE)));
}, { claude: { review: 'fill-root-refused' } }));
