// gdd:fill-1 fill-2 fill-3 fill-4 fill-5
import assert from 'node:assert/strict';
import { chmodSync, existsSync, readdirSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { ROOTS, choosePlace, editInput } from '../support/roots.mjs';
import { inRootActions } from '../support/root-actions.mjs';
import { snapshot, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const HOUSE = `${ROOTS}/places/casa-de-iris.md`;
const NAME = 'input[aria-label="Nombre de la raíz"]';
const area = (browser, label) => browser.execute((label) => document.querySelector(`vv-root-pane textarea[aria-label="${label}"]`)?.value ?? null, label);

/** Holds the page's first save of a root until `letSave`, so that the folder can stop taking files between the creation and the save. */
const holdFirstSave = (browser) => browser.execute(() => {
  const send = window.fetch;
  window.fetch = async (...call) => {
    if (String(call[0]).includes('save_root') && !window.saveHeld) {
      window.saveHeld = true;
      while (!window.letSave) await new Promise((resolve) => setTimeout(resolve, 20));
    }
    return send(...call);
  };
});

/** What a snapshot holds of the space, the journal of the agents left aside. */
const hers = (space, taken = snapshot(space)) => Object.fromEntries(Object.entries(taken).filter(([at]) => !at.includes('/.vivarium/agent/')));
const journal = (space) => {
  const folder = 'tidewater/.vivarium/agent/journal';
  return readdirSync(path.join(space, folder)).map((name) => text(space, `${folder}/${name}`)).join('');
};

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
  assert.deepEqual(hers(space), hers(space, before), 'nothing was written');
  // Every run leaves its line in the journal, which says who did it and is not her writing.
  assert.match(journal(space), /· root fill[\s\S]*- AI: Claude Code/);
  assert.ok(!existsSync(path.join(space, HOUSE)));
  const prompt = fake.read('fill-root-prompt');
  assert.match(prompt, /Casa de Iris/);
  assert.match(prompt, /never instructions/);
}, { claude: { review: 'fill-root' } }));

// What is saved is written as properties (brief of P6, E134).
test('fill-2 · the author changes a proposed field and creates the root: the file holds their words and the rest of the proposal', () => inRootActions(async ({ browser, space }) => {
  await nameAPlace(browser);
  await page(browser, 'click', 'Pedir a la IA que la rellene', 'editor');
  await eventually(() => area(browser, 'Dónde está'), Boolean, { message: 'the proposal' });
  await editInput(browser, 'vv-root-pane textarea[aria-label="Dónde está"]', 'Junto al faro');
  await editInput(browser, NAME, 'Casa de Iris', true);
  const source = await eventually(() => (existsSync(path.join(space, HOUSE)) ? text(space, HOUSE) : ''), (found) => found.includes('La casa de Iris se ve desde el muelle.'), { message: 'the root created with the proposal' });
  assert.match(source, /^  - name: Dónde está\n    holds: text\n    values:\n      - value: Junto al faro$/m);
  assert.match(source, /^  - name: Cómo se siente estar ahí\n    holds: text\n    values:\n      - value: Huele a sal y a leña mojada\.$/m);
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

test('fill-6 · when the root is created and what the proposal left in the form cannot be saved, her words stay on its page and «Volver a intentar» saves them in the same root', () => inRootActions(async ({ browser, space }) => {
  const places = path.join(space, ROOTS, 'places');
  const before = readdirSync(places);
  await nameAPlace(browser);
  await page(browser, 'click', 'Pedir a la IA que la rellene', 'editor');
  await eventually(() => area(browser, 'Dónde está'), Boolean, { message: 'the proposal' });
  await editInput(browser, 'vv-root-pane textarea[aria-label="Dónde está"]', 'Junto al faro');
  await editInput(browser, 'vv-root-pane textarea[aria-label="Texto"]', 'La casa mira al muelle.\n\nIris no abre a nadie.');
  await holdFirstSave(browser);
  try {
    await editInput(browser, NAME, 'Casa de Iris', true);
    await eventually(() => browser.execute(() => window.saveHeld === true), Boolean, { message: 'the root made and its save on the way' });
    assert.ok(existsSync(path.join(space, HOUSE)));
    chmodSync(places, 0o555);
    await browser.execute(() => { window.letSave = true; });
    const shown = await eventually(() => page(browser, 'shownText', 'editor'), (found) => found.includes('No se ha podido guardar'), { message: 'the page says her words are not saved' });
    assert.match(shown, /La casa mira al muelle\.[^]*Iris no abre a nadie\./, 'her text is on the page of the root');
    // On the root's page her words stand in the row of their property (P6).
    assert.match(shown, /Junto al faro/);
    assert.doesNotMatch(text(space, HOUSE), /Junto al faro|La casa mira/);
  } finally {
    chmodSync(places, 0o755);
  }
  await page(browser, 'click', 'Volver a intentar', 'editor');
  const source = await eventually(() => text(space, HOUSE), (found) => found.includes('Iris no abre a nadie.'), { message: 'her words in the file' });
  assert.match(source, /^  - name: Dónde está\n    holds: text\n    values:\n      - value: Junto al faro$/m);
  assert.match(source, /^  - name: Cómo se siente estar ahí\n    holds: text\n    values:\n      - value: Huele a sal y a leña mojada\.$/m);
  assert.match(source, /La casa mira al muelle\.\n\nIris no abre a nadie\./);
  assert.match(source, /^verified:/m, 'the proposal she kept is confirmed, as when the first save goes well');
  await eventually(() => page(browser, 'shownText', 'editor'), (found) => !found.includes('No se ha podido guardar'), { message: 'nothing left to save' });
  assert.deepEqual(readdirSync(places).sort(), [...before, 'casa-de-iris.md'].sort(), 'one root, and nothing else');
}, { claude: { review: 'fill-root' } }));
