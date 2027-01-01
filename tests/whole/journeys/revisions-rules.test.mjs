// The rows and filters of Revisiones (P16) that both apps draw; no window.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { passesRevision, revisionFilters, revisionOf } = await import('../../../ui/src/rules/notebook/revisions.ts');

const entry = (about, text = '') => ({ id: about, about, date: '2026-12-13', text, title: 'Cambio', details: [] });
const node = (status, firm) => ({ status, firm, level: { gender: 'feminine' } });

test('a row says its day and where its part stands; a part that is gone says the day alone', () => {
  assert.equal(revisionOf(entry('a'), node('scheduled', false)).meta, '13 dic · aprobada');
  assert.equal(revisionOf(entry('a'), node('published', true)).meta, '13 dic · publicada');
  assert.equal(revisionOf(entry('a'), undefined).meta, '13 dic');
});

test('the filters count what each lets through, and say «aprobadas» for a work that comes out together', () => {
  const rows = [revisionOf(entry('a', 'Porque sí.'), node('published', true)), revisionOf(entry('b'), node('draft', false))];
  assert.equal(passesRevision(rows[0], 'noReason'), false);
  assert.deepEqual(revisionFilters(rows, true).map(({ label }) => label), ['Todas · 2', 'En partes publicadas · 1', 'Sin motivo · 1']);
  assert.match(revisionFilters(rows, false)[1].label, /aprobad/i);
});
