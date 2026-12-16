// gdd:maps-1 maps-2 maps-3 maps-4 maps-5
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { inMaps, nodes, openChapterMap, openMap, selectChapter, toggleType } from '../support/maps.mjs';
import { openRootView } from '../support/roots.mjs';
import { snapshot, snapshotDiff } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const edges = (browser) => browser.execute(() => [...document.querySelectorAll('vv-map .vv-edge-label')].map((label) => label.textContent.trim()));
const lineKind = (browser, name) => browser.execute((name) => {
  const label = [...document.querySelectorAll('vv-map .vv-edge-label')].find((label) => label.textContent.trim() === name);
  return (label && document.getElementById(label.dataset.edge)?.getAttribute('class')) ?? '';
}, name);
const knownBy = (browser, name) => browser.execute((name) => {
  const node = [...document.querySelectorAll('vv-map .vv-node')].find((node) => node.querySelector('button').textContent.trim() === name);
  return node?.querySelector('.vv-knows')?.textContent.trim() ?? '';
}, name);

test('maps-1 · the general map connects the declared members and labels the line', () => inMaps(async (browser) => {
  await openMap(browser);
  const line = await browser.execute(() => {
    const label = [...document.querySelectorAll('.vv-edge-label')].find((item) => item.textContent.trim() === 'allies');
    const edge = document.getElementById(label.dataset.edge);
    return [edge.dataset.from, edge.dataset.to];
  });
  assert.deepEqual(line.sort(), ['Nora Vance', 'Theo']);
  assert.ok((await nodes(browser)).includes('El trato'));
  await toggleType(browser, 'Relaciones');
  assert.ok(!(await edges(browser)).includes('allies'));
  await toggleType(browser, 'Relaciones');
  assert.ok((await edges(browser)).includes('allies'));
  await page(browser, 'click', 'Acercar', 'editor');
  const scale = () => browser.execute(() => document.querySelector('vv-map .graph').style.transform);
  assert.match(await scale(), /scale\(1.25\)/);
  await page(browser, 'click', 'Centrar el mapa', 'editor');
  assert.match(await scale(), /scale\(1\)/);
}));

test('maps-1 · the card of a root lists its lines, and each one opens the panel of the line from the keyboard', () => inMaps(async (browser) => {
  await openMap(browser);
  // Reaching a node with the keyboard points at it: its card takes the panel.
  await browser.execute(() => [...document.querySelectorAll('vv-map .vv-node button')].find((node) => node.textContent.trim() === 'Nora Vance').focus());
  const listed = await eventually(() => browser.execute(() => [...document.querySelectorAll('vv-map-detail .lines button')].map((line) => [line.querySelector('.with').textContent.trim(), line.querySelector('.kind').textContent.trim(), line.getAttribute('aria-label')])), (lines) => lines.length >= 2, { message: 'the lines in the card' });
  const found = Object.fromEntries(listed.map(([name, kind]) => [name, kind]));
  assert.equal(found.Theo, 'allies');
  assert.equal(found.Iris, 'la marea entre ellas');
  assert.ok(listed.every(([, , name]) => /^Línea con /.test(name)), 'each line has a name a screen reader can say');
  await browser.execute(() => [...document.querySelectorAll('vv-map-detail .lines button')].find((line) => line.querySelector('.with').textContent.trim() === 'Theo').click());
  await eventually(() => browser.execute(() => document.querySelector('vv-map-edge .root-title')?.textContent.trim() ?? ''), (title) => title.length > 0, { message: 'the panel of that line' });
}));

test('maps-2 · a chapter contains only the roots mentioned there and their relationships', () => inMaps(async (browser) => {
  await openMap(browser);
  await openChapterMap(browser);
  await eventually(() => nodes(browser), (names) => names.length === 5, { message: 'only the roots from chapter 5' });
  assert.deepEqual(await nodes(browser), ['Iris', 'La campana', 'Las cartas', 'Nora Vance', 'Theo']);
  assert.ok((await edges(browser)).includes('allies'));
  await selectChapter(browser, 'Capítulo 2');
  await eventually(() => nodes(browser), (names) => names.length === 3, { message: 'only the roots from chapter 2' });
  assert.deepEqual(await nodes(browser), ['Iris', 'Las cartas', 'Nora Vance']);
  assert.ok(!(await edges(browser)).includes('allies'));
}));

test('maps-1 · the open map updates a relationship label and its branch provenance', () => inMaps(async (browser, space) => {
  await openMap(browser);
  const part = 'branches/ep3-harvest-festival/ch-05-iris/part-2.md';
  const relationship = path.join(space, 'tidewater/roots/relationships/allies.md');
  const previous = readFileSync(relationship, 'utf8');
  writeFileSync(relationship, previous.replace(
    'x-vivarium-label: allies',
    `x-vivarium-label: allies at the pier\nsources:\n  - {id: pier, resource: ../../${part}}`,
  ));
  await eventually(() => lineKind(browser, 'allies at the pier'), (kind) => kind.split(' ').includes('draft'), { message: 'the new label has draft provenance' });
  assert.ok(!(await edges(browser)).includes('allies'));
  const branch = path.join(space, 'tidewater', part);
  writeFileSync(branch, readFileSync(branch, 'utf8').replace('status: draft', 'status: stable'));
  await eventually(() => lineKind(browser, 'allies at the pier'), (kind) => kind.split(' ').includes('relationship'), { message: 'the relationship is firm once its source is published' });
}));

test('maps-3 · a root learns a fact only at the declared point in branch order', () => inMaps(async (browser, space) => {
  const branch = path.join(space, 'tidewater/branches/ep3-harvest-festival/ch-02/part-1.md');
  writeFileSync(branch, readFileSync(branch, 'utf8').replace('guardaron Las cartas', 'lo guardaron'));
  await openMap(browser);
  await openChapterMap(browser);
  await selectChapter(browser, 'Capítulo 2');
  await eventually(() => knownBy(browser, 'Iris'), (text) => text === 'sabe: Las cartas', { message: 'Iris already knows' });
  assert.deepEqual(await nodes(browser), ['Iris', 'Nora Vance']);
  assert.equal(await knownBy(browser, 'Nora Vance'), 'no sabe: Las cartas');
  await selectChapter(browser, 'Capítulo 3');
  await eventually(() => knownBy(browser, 'Nora Vance'), (text) => text === 'sabe: Las cartas', { message: 'Nora learns in part (3 I)' });
}));

test('maps-4 and maps-5 · a node opens its root and browsing leaves author bytes alone', () => inMaps(async (browser, space) => {
  const authorFiles = () => Object.fromEntries(Object.entries(snapshot(space)).filter(([file]) => !file.includes('/.vivarium/index.sqlite')));
  const before = authorFiles();
  await openMap(browser);
  await openChapterMap(browser);
  await selectChapter(browser, 'Capítulo 2');
  await page(browser, 'click', 'Nora Vance', 'editor');
  await openRootView(browser, 'Nora Vance');
  assert.equal(snapshotDiff(before, authorFiles()), '');
}));
