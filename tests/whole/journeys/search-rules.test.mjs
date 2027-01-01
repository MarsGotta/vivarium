// The rules of «Buscar en toda la obra» that need no window (E90, E91, E92, E94).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { filtersOf, listed, listKey, piecesOf, placedMatches, positionOf, totalOf } = await import('../../../ui/src/rules/search/search.ts');
const { faceOf, shortName } = await import('../../../ui/src/rules/search/search-faces.ts');
const { oneWords, outsideRow } = await import('../../../ui/src/rules/writing/outside-files.ts');
const { listName } = await import('../../../ui/src/rules/tree/tree.ts');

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

/** A branch as the engine names it: `short` where there is room for what holds it, `code` where there is not. */
const branch = (id, parentId, short, code = short, title = null) => ({ id, parentId, short, code, title, name: null, level: { noun: 'parte', gender: 'feminine' } });
const nodes = [
  branch('storm', null, '2 · El temporal', undefined, 'El temporal'),
  branch('storm/8', 'storm', '8 · Nora', undefined, 'Nora'),
  branch('storm/8/3', 'storm/8', '8 · Nora (III)', '8 (III)'),
  branch('storm/8/4', 'storm/8', '8 (IV) · La campana', '8 (IV)', 'La campana'),
  branch('storm/5', 'storm', 'Capítulo 5'),
  branch('storm/5/2', 'storm/5', 'Capítulo 5 (II)', '5 (II)'),
  branch('storm/eve', 'storm', 'Víspera · Lena', undefined, 'Lena'),
];

test('E16, E90 · a list names a part with the title of its chapter, «8 (III) · Nora», and a sentence says «8 (III)» (Buscar, CambiosFuera)', () => {
  assert.deepEqual(nodes.map((node) => listName(node, nodes)), ['2 · El temporal', '8 · Nora', '8 (III) · Nora', '8 (IV) · La campana', 'Capítulo 5', '5 (II)', 'Víspera · Lena']);
  const changed = outsideRow({ id: 'storm/8/3', place: 'branch', change: 'changed', name: '8 (III)' }, { nodes, documents: [], types: [] });
  assert.deepEqual([changed.name, changed.full], ['8 (III)', '8 (III) · Nora']);
  const place = { area: 'branches', branchId: 'storm/8/3', short: '8 (III)', groupId: 'storm', groupLabel: '2 · El temporal', groupTitle: 'El temporal' };
  const work = { branchNames: new Map(nodes.map((node) => [node.id, listName(node, nodes)])), statuses: new Map([['storm/8/3', 'borrador']]) };
  assert.deepEqual([faceOf({ place }, work).title, faceOf({ place }, work).small], ['8 (III) · Nora', 'El temporal · borrador']);
  assert.equal(faceOf({ place }, work, { grouped: true }).small, 'borrador', 'inside its open group, whose line already says where it is (BuscarMuchos)');
  assert.deepEqual([shortName(place, work), shortName({ ...place, branchId: 'storm/8', short: '8 · Nora' }, work)], ['8 (III)', '8 · Nora'], 'in a sentence, and a chapter with its title');
});

test('E16 · of a document of the work, a sentence with «documento» agrees with it and one about its name with the name (CambiosFuera)', () => {
  const documents = [{ id: 'zeed.md', kind: 'zeed', name: 'Semilla' }];
  const said = (change, marked = false) => {
    const row = outsideRow({ id: 'zeed.md', place: 'document', change, name: 'Semilla' }, { nodes: [], documents, types: [] });
    return oneWords(row, { at: 0 }, 0, marked);
  };
  assert.equal(said('changed', true).title, 'Este documento ha cambiado fuera');
  assert.equal(said('renamed').body, 'Sigue siendo el mismo documento. Nada se ha roto.');
  assert.equal(said('missing').body, 'La borraron o la movieron fuera de Vivarium.');
  assert.equal(said('changed').title, 'La Semilla ha cambiado fuera de Vivarium');
});
