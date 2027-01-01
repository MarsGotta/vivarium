// «Vistas» of the Árbol: what its rows and its notice say. The rule is plain TypeScript with no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { viewName, viewNewsWords, viewRows } = await import('../../../ui/src/rules/story/work-views.ts');

test('E168 · folded, only the view on screen stays in sight; open, they are all there', () => {
  const shown = ['chronology', 'discoveries', 'calendar'];
  assert.deepEqual(viewRows(shown, false, null), []);
  assert.deepEqual(viewRows(shown, false, 'discoveries'), ['discoveries']);
  assert.deepEqual(viewRows(shown, true, 'discoveries'), shown);
});

test('E167 · the views carry their names, and the material the one of the work', () => {
  const names = ['chronology', 'discoveries', 'material', 'calendar'].map((kind) => viewName(kind, 'Canon'));
  assert.deepEqual(names, ['Cronología', 'Descubrimientos', 'Canon', 'Calendario']);
});

test('E161 · the notice says which view appeared, and what has the date', () => {
  assert.equal(viewNewsWords({ view: 'chronology', dated: 'Glicinia' }, 'Material'), 'Ya tienes Cronología: «Glicinia» tiene fecha');
  assert.equal(viewNewsWords({ view: 'discoveries', dated: null }, 'Material'), 'Ya tienes Descubrimientos');
});
