// gdd:E15, E51, E153 — What becomes of the text in the editor when the author changes the tree around it: whether it is still the same
// one, wherever its file is, and what takes its place when it is not there any more. The rules are plain TypeScript with no framework,
// so they are run as they are.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { becameOf, neighbourKept } = await import('../../../ui/src/rules/tree/tree.ts');

const EP3 = 'branches/ep3/branch.md';
const CH5 = 'branches/ep3/ch-05/branch.md';
const CH6 = 'branches/ep3/ch-06/branch.md';
const [ONE, TWO, SIX] = ['branches/ep3/ch-05/part-1.md', 'branches/ep3/ch-05/part-2.md', 'branches/ep3/ch-06/part-1.md'];
const row = (id, parentId, headless = false) => ({ id, parentId, headless });
const TREE = [row(EP3, null), row(CH5, EP3), row(ONE, CH5), row(TWO, CH5), row(CH6, EP3), row(SIX, CH6)];
const without = (...gone) => TREE.filter(({ id }) => !gone.includes(id));
const UNFOLDED = new Set([EP3, CH5, CH6]);

const view = (id, more = {}) => ({
  id, level: { id: 'part', verse: false }, label: 'Parte (II)', reference: 'parte II', trail: ['Episodio 3', 'Capítulo 5', 'Parte (II)'], publishable: true, revision: 'r1', ...more,
});
const shown = (id, revision = 'r1') => ({ view: view(id), revision });

test('a text nothing happened to is left as it is, whatever else changed in the tree', () => {
  assert.equal(becameOf(shown(TWO), view(TWO), TREE, without(ONE)), 'same');
  // What she has saved since it opened is what it holds now.
  assert.equal(becameOf(shown(TWO, 'r2'), view(TWO, { revision: 'r2' }), TREE, TREE), 'same');
});

test('a text is read again when something was written in its file', () => {
  assert.equal(becameOf(shown(TWO), view(TWO, { revision: 'r2' }), TREE, TREE), 'rewritten');
});

test('a text goes on in the editor wherever its file was taken, and with the names it has now', () => {
  const moved = [...without(TWO), row('branches/ep3/ch-06/part-2.md', CH6)];
  assert.equal(becameOf(shown(TWO), view('branches/ep3/ch-06/part-2.md'), TREE, moved), 'elsewhere');
  assert.equal(becameOf(shown(TWO), view(TWO, { label: 'Parte (I)' }), TREE, TREE), 'elsewhere');
  assert.equal(becameOf(shown(TWO), view(TWO, { trail: ['Episodio 3', 'Capítulo 4', 'Parte (II)'] }), TREE, TREE), 'elsewhere');
  assert.equal(becameOf(shown(TWO), view(TWO, { level: { id: 'part', verse: true } }), TREE, TREE), 'elsewhere');
});

test('a text goes when it has no file any more, or when the tree has it no more', () => {
  assert.equal(becameOf(shown(TWO), null, TREE, without(TWO)), 'gone');
  // An archived part keeps its file, with a mark in it.
  assert.equal(becameOf(shown(TWO), view(TWO, { revision: 'r2' }), TREE, without(TWO)), 'gone');
});

test('a note or a document of the work, which is no branch, stays through any change of the tree', () => {
  assert.equal(becameOf(shown('notebook/apuntes.md'), view('notebook/apuntes.md'), TREE, without(TWO)), 'same');
});

test('the row before a part that left takes its place, and the one after it when there is none', () => {
  assert.equal(neighbourKept(TREE, TWO, without(TWO), UNFOLDED), ONE);
  assert.equal(neighbourKept(TREE, ONE, without(ONE), UNFOLDED), CH5);
  assert.equal(neighbourKept([row(ONE, null), row(TWO, null)], ONE, [row(TWO, null)], new Set()), TWO);
  assert.equal(neighbourKept([row(ONE, null)], ONE, [], new Set()), null);
});

test('a part that left with what holds it gives its place to a row that stays', () => {
  assert.equal(neighbourKept(TREE, SIX, without(CH6, SIX), UNFOLDED), TWO);
});

test('a part folded away gives its place to the row that holds it, or next to that one, and not to an unrelated one', () => {
  const folded = new Set([EP3, CH5]);
  assert.equal(neighbourKept(TREE, SIX, without(SIX), folded), CH6);
  assert.equal(neighbourKept(TREE, SIX, without(CH6, SIX), folded), TWO);
  assert.equal(neighbourKept(TREE, TWO, without(TWO), new Set([EP3])), CH5);
});

test('a note that is gone gives its place to no part', () => {
  assert.equal(neighbourKept(TREE, 'notebook/apuntes.md', TREE, UNFOLDED), null);
});

test('a group with no text of its own takes no place', () => {
  const grouped = [row(EP3, null), row('branches/ep3/ch-05', EP3, true), row(ONE, 'branches/ep3/ch-05')];
  assert.equal(neighbourKept(grouped, ONE, grouped.slice(0, 2), new Set([EP3, 'branches/ep3/ch-05'])), EP3);
});
