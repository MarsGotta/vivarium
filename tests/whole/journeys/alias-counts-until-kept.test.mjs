// gdd:roots-8 — polish 5b (U2): an alias that is a whole word of a person's name («Anderson» for a house, the surname of Catherine
// Anderson) counts no mentions until the author keeps it in Salud, and the root's page says so quietly; once kept it counts as before.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { PART_2 } from '../support/paths.mjs';
import { ROOTS, openRoot } from '../support/roots.mjs';
import { inRootActions } from '../support/root-actions.mjs';
import { eventually } from '../support/ui.mjs';

const HOUSE = '---\ntype: Place\ntitle: Casa de los Anderson\nx-vivarium-alias:\n  - Anderson\n---\n\nLa casa del final de la calle.\n';
const CATHERINE = '---\ntype: Character\ntitle: Catherine Anderson\n---\n\nCatherine espera.\n';
const PART = ['---', 'type: Branch', 'x-vivarium-level: part', 'status: draft', 'x-vivarium-order: 2', '---', '', 'La señora Anderson sigue ingresada.', ''].join('\n');

const prepare = (kept) => (space) => {
  writeFileSync(path.join(space, ROOTS, 'places/casa-de-los-anderson.md'), HOUSE);
  writeFileSync(path.join(space, ROOTS, 'characters/catherine-anderson.md'), CATHERINE);
  writeFileSync(path.join(space, PART_2), PART);
  if (kept) {
    mkdirSync(path.join(space, 'tidewater/.vivarium'), { recursive: true });
    writeFileSync(path.join(space, 'tidewater/.vivarium/kept-aliases.json'), '["anderson"]');
  }
};

const page = (browser) => browser.execute(() => ({
  mentions: document.querySelector('vv-root-mentions')?.innerText.replace(/\s+/g, ' ') ?? '',
  aliases: document.querySelector('vv-root-aliases')?.innerText.replace(/\s+/g, ' ') ?? '',
}));

test('roots-8 · «Anderson» for a house counts no mentions and the page says why, until the author keeps it', () => inRootActions(async ({ browser }) => {
  await openRoot(browser, 'Casa de los Anderson');
  const shown = await eventually(() => page(browser), (found) => found.aliases.includes('Anderson') && !found.mentions.includes('Recalculando'), { message: 'the page of the house' });
  assert.match(shown.aliases, /No cuenta menciones hasta que lo decidas en Salud/);
  assert.match(shown.mentions, /El alias «Anderson» no cuenta hasta que lo decidas en Salud · Abrir Salud/, 'the family name is not the house, and the box says why');
  assert.match(shown.mentions, /Añadir alias/);
}, { prepare: prepare(false) }));

test('roots-8 · once the author keeps the alias in Salud it counts as it always did, and the page says nothing', () => inRootActions(async ({ browser }) => {
  await openRoot(browser, 'Casa de los Anderson');
  const shown = await eventually(() => page(browser), (found) => found.aliases.includes('Anderson') && !found.mentions.includes('Recalculando'), { message: 'the page of the house' });
  assert.doesNotMatch(shown.aliases, /No cuenta menciones/);
  assert.doesNotMatch(shown.mentions, /no cuenta hasta/);
  assert.match(shown.mentions, /1 en 1 capítulo/, 'the one mention of the family name counts again');
}, { prepare: prepare(true) }));
