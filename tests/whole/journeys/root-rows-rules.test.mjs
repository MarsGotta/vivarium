// The rows of the list of roots as the engine says what was written in their files (ui/src/rules/roots/roots.ts).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { revisedRows, rowPut } = await import('../../../ui/src/rules/roots/roots.ts');

const row = (id, more = {}) => ({ id, revision: 'first', name: id, aliases: [], uncountedAliases: [], ...more });

test('root-rows-rules-1 · a written root has its new revision on its row, and no other row moves', () => {
  const rows = [row('nora'), row('theo')];
  const [nora, theo] = revisedRows(rows, [['nora', 'second'], ['gone', 'second']]);
  assert.deepEqual(nora, row('nora', { revision: 'second' }));
  assert.equal(theo, rows[1], 'the very same row');
});

test('root-rows-rules-2 · nothing is redrawn for what the rows already say', () => {
  const rows = [row('nora')];
  assert.equal(revisedRows(rows, [['nora', 'first'], ['gone', 'second']]), null);
});

test('root-rows-rules-3 · a root read alone does not take from its row which aliases count no mentions', () => {
  const house = row('house', { aliases: ['Atkinson', 'La casa'], uncountedAliases: ['Atkinson'] });
  // What one file says of itself never knows the names of the others.
  const [saved] = rowPut([house], row('house', { revision: 'second', aliases: ['Atkinson'] }), 'house');
  assert.deepEqual(saved.uncountedAliases, ['Atkinson']);
  assert.equal(saved.revision, 'second');
  const [dropped] = rowPut([house], row('house', { aliases: ['La casa'] }), 'house');
  assert.deepEqual(dropped.uncountedAliases, []);
});
