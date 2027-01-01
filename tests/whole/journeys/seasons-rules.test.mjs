// LibreCrono: the months each root says, read by the engine, and the roots with no date yet. The rule is plain TypeScript with no
// framework, so it is run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { inMonth, seasonsOf } = await import('../../../ui/src/rules/story/seasons.ts');

const end = (month, year = null) => ({ year, beforeEra: false, month, day: null });
const date = (from, to = from, approximate = false) => ({ kind: 'date', from, to, approximate, era: 'a. C.', epoch: false });
const READINGS = {
  'de octubre a noviembre': date(end(10), end(11)),
  'hacia 1920': date(end(null, 1920), end(null, 1920), true),
  'cuando madure': { kind: 'text' },
};
const moment = (name, words) => ({ name, holds: 'moment', values: words ? [{ words: [words] }] : [] });
const OF = { rye: [moment('Siembra', 'de octubre a noviembre')], mill: [moment('Desde cuándo', 'hacia 1920')], fig: [moment('Siega', 'cuando madure')], nut: [], salt: [] };

const seasons = seasonsOf({
  catalogue: { types: [], groups: [], roots: ['rye', 'mill', 'fig', 'nut', 'salt'].map((id) => ({ id, name: id, typeId: id === 'salt' ? 'Plain' : 'Plant' })) },
  templates: [{ id: 'Plant', properties: [{ name: 'Siembra', holds: 'moment' }] }],
  properties: (root) => OF[root],
  understand: (words) => READINGS[words] ?? null,
});

test('E162 · months are drawn over the year, a year is written, and what dates nothing waits for a date', () => {
  assert.deepEqual(seasons.legend, ['Siembra', 'Desde cuándo']);
  assert.deepEqual(seasons.rows.map((row) => row.id), ['rye', 'mill']);
  const { from, soft, written } = seasons.rows[1].seasons[0];
  assert.deepEqual({ from, soft, written }, { from: null, soft: true, written: 'hacia 1920' });
  assert.deepEqual(seasons.undated.map((root) => root.id), ['fig', 'nut']);
  assert.deepEqual([9, 10, 11, 12].map((month) => inMonth(seasons.rows[0].seasons[0], month)), [false, true, true, false]);
});
