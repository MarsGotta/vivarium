// The rules of «Buscar en toda la obra» that need no window (E90, E91, E92, E94).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { filtersOf, listed, listKey, piecesOf, placedMatches, positionOf, totalOf } = await import('../../../ui/src/rules/search.ts');

const counts = { total: 9, branches: 4, roots: 2, tree: 0, notebook: 2, material: 0, conversations: 1 };

test('E90 · the chips say each place with its number; a place with none has none, unless it is the one chosen', () => {
  assert.deepEqual(filtersOf(counts, null).map((chip) => [chip.filter, chip.count]), [[null, 9], ['branches', 4], ['roots', 2], ['notebook', 2], ['conversations', 1]]);
  assert.deepEqual(filtersOf(counts, 'tree').map((chip) => chip.filter), [null, 'branches', 'roots', 'tree', 'notebook', 'conversations']);
  assert.equal(totalOf(counts, 'roots'), 2);
  assert.equal(totalOf(counts, null), 9);
});

test('the material has its place after the notebook and before the conversations', () => {
  assert.deepEqual(filtersOf({ ...counts, total: 11, material: 2 }, null).map((chip) => chip.filter), [null, 'branches', 'roots', 'notebook', 'material', 'conversations']);
  assert.equal(positionOf({ ...counts, material: 2 }, 'conversations', 10), 0);
});

test('E92 · a result stands where it is among those of the filter that is on', () => {
  assert.equal(positionOf(counts, null, 6), 6);
  assert.equal(positionOf(counts, 'notebook', 6), 0);
  assert.equal(positionOf(counts, 'conversations', 8), 0);
});

test('E91 · a sentence is cut at its matches, and they are found again where it is read', () => {
  assert.deepEqual(piecesOf('la barca vieja', [{ start: 3, end: 8 }]), [{ text: 'la ', hit: false }, { text: 'barca', hit: true }, { text: ' vieja', hit: false }]);
  const read = 'La barca salió. Nadie vio la barca después.';
  assert.deepEqual(placedMatches(read, 'Nadie vio la barca después.', [{ start: 13, end: 18 }]), [{ start: 29, end: 34 }]);
  assert.deepEqual(placedMatches('nada de eso', 'la barca', [{ start: 3, end: 8 }]), []);
});

test('E94 · only the open groups are listed, in order, and what was taken off is not', () => {
  const report = { counts, areas: [{ area: 'branches', count: 4, groups: [{ id: 'one' }, { id: 'two' }] }, { area: 'notebook', count: 2, groups: [] }] };
  const result = (ordinal) => ({ ordinal });
  const lists = new Map([[listKey('branches', 'one'), [result(0)]], [listKey('branches', 'two'), [result(2)]], [listKey('notebook', null), [result(6), result(7)]]]);
  const ordinals = (held, filter = null) => listed(report, filter, held).map((one) => one.ordinal);
  assert.deepEqual(ordinals({ lists, open: new Set(), removed: new Set() }), [6, 7]);
  assert.deepEqual(ordinals({ lists, open: new Set(['branches/two']), removed: new Set([6]) }), [2, 7]);
  assert.deepEqual(ordinals({ lists, open: new Set(['branches/two']), removed: new Set() }, 'branches'), [2]);
});
