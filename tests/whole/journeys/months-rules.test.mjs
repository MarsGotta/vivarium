// LibreCrono's rules on the Mac: what a month opens or closes and the order of reading. Plain TypeScript with
// no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { byFirstNamed, datedKinds, firstPlace, turnsIn, undatedByKind } = await import('../../../ui/src/rules/publishing/months-view.ts');

const season = (property, from, to) => ({ property, colour: 0, from, to, written: '', soft: false });
const row = (id, kind, ...seasons) => ({ id, name: id, kind, seasons });
const TYPES = [{ id: 'Grain', label: 'Grano', plural: 'Granos', icon: 'wheat' }, { id: 'Way', label: 'Modo', plural: 'Modos', icon: 'hand' }];

test('E162 · a month says what it opens and closes, and nothing of what goes on through it', () => {
  const rows = [row('rye', 'Grain', season('Siembra', 10, 11)), row('fig', 'Grain', season('Siega', 11, 11)), row('oat', 'Grain', season('Siega', 9, 12))];
  assert.deepEqual(turnsIn(rows, 11).map((turn) => [turn.name, turn.turn]), [['rye', 'last'], ['fig', 'only']]);
  assert.deepEqual(turnsIn(rows, 10).map((turn) => [turn.name, turn.turn]), [['rye', 'first']]);
});

test('E162 · kinds come in the catalogue\'s order with their own words, and the undated are told by kind', () => {
  assert.deepEqual(datedKinds([row('a', 'Way'), row('b', 'Grain')], TYPES).map((kind) => kind.many), ['Granos', 'Modos']);
  const told = undatedByKind([{ id: 'x', name: 'x', kind: 'Way' }], TYPES);
  assert.deepEqual(told.map((group) => [group.kind.one, group.roots.length]), [['Modo', 1]]);
});

test('E162 · the order of reading follows the first text that names each root, and the unnamed stay last', () => {
  assert.equal(firstPlace([{ branchId: 'b', paragraph: 0 }, { branchId: 'a', paragraph: 3 }], ['a', 'b']), 3);
  assert.equal(firstPlace([{ branchId: 'elsewhere', paragraph: 0 }], ['a']), null);
  const order = byFirstNamed([row('unnamed', 'Way'), row('late', 'Way'), row('early', 'Way')], new Map([['late', 5], ['early', 1]]));
  assert.deepEqual(order.map((one) => one.id), ['early', 'late', 'unnamed']);
});
