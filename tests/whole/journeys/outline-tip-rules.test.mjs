// gdd:outline-edit-1 — The card of a part or of a chapter pointed at says it has no summary, as DocEscaleta draws it, rather than
// leaving its title and its foot with nothing between.
// The rule is plain TypeScript with no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { groupTip, unitTip } = await import('../../../ui/src/rules/documents/outline-edit.ts');
const { statusWithDay } = await import('../../../ui/src/rules/documents/outline.ts');

const type = { noun: 'parte', plural: 'partes', gender: 'feminine' };
const view = { states: ['publicado', 'borrador', 'por escribir'], unitType: type, groupType: { noun: 'capítulo', plural: 'capítulos', gender: 'masculine' }, eveType: null };
const unit = (...line) => ({ title: '4 · El temporal', narrator: null, eve: false, state: 'planned', group: 0, line: line.map((text) => ({ text })) });

test('outline-edit-1 · a part with no sentence says so in its card', () => {
  assert.equal(unitTip(unit(), view).body, 'Sin resumen todavía.');
  assert.equal(unitTip(unit('Vuelve el ', 'temporal.'), view).body, 'Vuelve el temporal.');
});

test('outline-edit-1 · a chapter says the first sentence of its parts, or that it has none', () => {
  const group = { number: 3, label: '', narrator: null };
  const tip = (...units) => groupTip(group, 0, { units }, view).body;
  assert.equal(tip(unit(), unit()), 'Sin resumen todavía.');
  assert.equal(tip(unit(), unit('Sube el agua.')), 'Sube el agua.');
});

// A part with a day is approved for her, whichever way its file keeps it: the row says the day of both.
test('outline-day-1 · an approved part with its day says it, and a draft says only that it is one', () => {
  assert.equal(statusWithDay('approved', type, '2026-12-11'), 'aprobada · vie 11 dic');
  assert.equal(statusWithDay('scheduled', type, '2026-12-11'), 'aprobada · vie 11 dic');
  assert.equal(statusWithDay('approved', type, null), 'aprobada');
  assert.equal(statusWithDay('draft', type, '2026-12-11'), 'borrador');
});
