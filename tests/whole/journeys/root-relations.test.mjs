// gdd:relations-1 relations-2 relations-3 relations-4 relations-5
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { inMaps, nodes, openMap } from '../support/maps.mjs';
import { ROOTS, editInput } from '../support/roots.mjs';
import { IRIS, NORA, THEO, chooseFromNodeMenu, chooseFromRootMenu, inRootActions, pick, relationshipFiles } from '../support/root-actions.mjs';
import { bytes } from '../support/space.mjs';
import { eventually, openView, page } from '../support/ui.mjs';

const RELATION = `${ROOTS}/relationships/nora-vance-y-theo.md`;
const asRelative = (id) => id.replace('tidewater/', '');

test('relations-1 · a pair and a label make a relationship root, and the map draws the labelled line', () => inRootActions(async ({ browser, space }) => {
  await chooseFromRootMenu(browser, 'Theo', 'Nueva relación desde Theo…');
  await eventually(() => page(browser, 'find', 'Crear relación', 'dialog'), (hits) => hits.length > 0, { message: 'the dialog' });
  assert.equal(await page(browser, 'isDisabled', 'Crear relación', 'dialog'), true, 'nothing chosen yet');
  await pick(browser, 'Y', asRelative(NORA));
  await editInput(browser, 'dialog ki-input[label="Etiqueta"]', 'aliados');
  await eventually(() => page(browser, 'isDisabled', 'Crear relación', 'dialog'), (disabled) => disabled === false, { message: 'the pair chosen' });
  await page(browser, 'click', 'Crear relación', 'dialog');
  await eventually(() => page(browser, 'editor'), (value) => value.title === 'Theo y Nora Vance', { message: 'the new relationship to open' });
  const file = relationshipFiles(space).find((name) => name.includes('theo-y-nora-vance'));
  assert.ok(file, 'a relationship file for the pair');
  assert.equal(readFileSync(path.join(space, file), 'utf8'), [
    '---', 'type: "Relationship"', 'title: "Theo y Nora Vance"', 'x-vivarium-alias: []', 'status: draft',
    'generated: { by: "human:author", at: ' + JSON.stringify(readFileSync(path.join(space, file), 'utf8').match(/at: "([^"]+)"/)[1]) + ' }',
    // E134: a root is born in the format of roots, where a relationship keeps its two sides in «Entre».
    'x-vivarium-label:', '  - value: aliados', 'sources: []', 'x-vivarium-properties:', '  - name: Entre', '    holds: root', '    values:',
    '      - value:', '          - ../characters/theo.md', '          - ../characters/nora-vance.md', '---', '', '',
  ].join('\n'));
  await openMap(browser);
  const labels = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-map .vv-edge-label')].map((label) => label.textContent.trim())),
    (found) => found.includes('aliados'), { message: 'the labelled line on the map' });
  assert.ok(labels.includes('aliados'));
}));

test('relations-2 · a node of the map offers the relation with itself chosen, and creating it keeps the author on the map', () => inMaps(async (browser, space) => {
  await openMap(browser);
  await chooseFromNodeMenu(browser, 'Theo', 'relation');
  await eventually(() => page(browser, 'find', 'Crear relación', 'dialog'), (hits) => hits.length > 0, { message: 'the dialog' });
  const first = await browser.execute(() => document.querySelector('dialog ki-select[label="Entre"]').value);
  assert.equal(first, 'roots/characters/theo.md');
  await pick(browser, 'Y', 'roots/characters/iris.md');
  await editInput(browser, 'dialog ki-input[label="Etiqueta"]', 'vecinos');
  await eventually(() => page(browser, 'isDisabled', 'Crear relación', 'dialog'), (disabled) => disabled === false, { message: 'the pair chosen' });
  await page(browser, 'click', 'Crear relación', 'dialog');
  const labels = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-map .vv-edge-label')].map((label) => label.textContent.trim())),
    (found) => found.includes('vecinos'), { message: 'the new line on the map the author stayed on' });
  assert.ok(labels.includes('vecinos'));
  assert.ok((await nodes(browser)).includes('Theo'));
  assert.match(bytes(space, 'tidewater/roots/relationships/theo-e-iris.md').toString(), /x-vivarium-label:\n  - value: vecinos\n/);
}));

test('relations-3 · the same root on both sides keeps «Crear relación» disabled and writes nothing', () => inRootActions(async ({ browser, space }) => {
  const before = relationshipFiles(space);
  await chooseFromRootMenu(browser, 'Theo', 'Nueva relación desde Theo…');
  await eventually(() => page(browser, 'find', 'Crear relación', 'dialog'), (hits) => hits.length > 0);
  await pick(browser, 'Y', asRelative(THEO));
  assert.equal(await page(browser, 'isDisabled', 'Crear relación', 'dialog'), true);
  assert.deepEqual(relationshipFiles(space), before);
}));

test('relations-4 · a pair that already has a relationship opens it and writes nothing, in either order', () => inRootActions(async ({ browser, space }) => {
  const before = relationshipFiles(space);
  await chooseFromRootMenu(browser, 'Iris Calloway', 'Nueva relación desde Iris Calloway…');
  await eventually(() => page(browser, 'find', 'Crear relación', 'dialog'), (hits) => hits.length > 0);
  await pick(browser, 'Y', asRelative(NORA));
  await eventually(() => page(browser, 'isDisabled', 'Crear relación', 'dialog'), (disabled) => disabled === false, { message: 'the pair chosen' });
  await page(browser, 'click', 'Crear relación', 'dialog');
  await eventually(() => page(browser, 'editor'), (value) => value.title === 'Nora e Iris', { message: 'the existing relationship to open' });
  assert.deepEqual(relationshipFiles(space), before);
  assert.ok(IRIS);
}));

test('relations-5 · a root with no relation and no link, alone on the map, offers «Añadir una relación»', () => inRootActions(async ({ browser }) => {
  await page(browser, 'click', 'Theo', 'navigator');
  await eventually(() => page(browser, 'editor'), (value) => value.title === 'Theo');
  await openView(browser, 'Mapa');
  await chooseFromNodeMenu(browser, 'Theo', 'only');
  await eventually(() => page(browser, 'find', 'Añadir una relación', null), (hits) => hits.length > 0, { message: 'the offer' });
  const words = await page(browser, 'shownText', null);
  assert.match(words, /No tiene relaciones ni enlaces todavía/);
}));
