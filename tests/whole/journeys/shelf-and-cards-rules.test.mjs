// The list of the material and the values of a property, as both apps draw them (P18, E138); no window.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { shelvesOf } = await import('../../../ui/src/rules/material/shelf.ts');
const { livesIn, sinceTaken, valueCards } = await import('../../../ui/src/rules/roots/root-page.ts');

const thing = (id, title, kind) => ({ id, title, kind, media: null, pictures: [], lines: 0, attributed: 0, proposed: 0 });

test('the material comes under its kinds and then the transcripts, which never share a heading with it', () => {
  const shelves = shelvesOf([thing('canon/pilot.md', 'Pilot', 'transcript'), thing('material/talk.md', 'Una charla', 'interview')], 'Canon');
  assert.deepEqual(shelves.map((shelf) => shelf.transcripts), [false, true]);
  assert.equal(new Set(shelves.map((shelf) => shelf.label)).size, shelves.length);
  assert.equal(shelves[0].items[0].row, 'Una charla');
});

const value = (words, since = null) => ({ words: [words], since, source: null, of: null, who: null });
const property = { name: 'Edad', holds: 'text', options: [], values: [value('19 años')] };

test('a value she is writing stands above the ones of the file, unless one already holds from there', () => {
  assert.deepEqual(valueCards('roots/nora.md', property, [], null).map((card) => card.index), [0]);
  assert.deepEqual(valueCards('roots/nora.md', property, [], { since: '../b.md' }).map((card) => card.index), [null, 0]);
  assert.deepEqual(valueCards('roots/nora.md', property, [], { since: null }).map((card) => card.index), [0]);
  assert.deepEqual(valueCards('roots/nora.md', { ...property, values: [] }, [], null).map((card) => card.index), [null]);
});

test('a moment that already holds another value is asked about, and where the property lives is said', () => {
  assert.equal(sinceTaken({ root: 'roots/nora.md', nodes: [] }, property, 0, null), null);
  assert.deepEqual(sinceTaken({ root: 'roots/nora.md', nodes: [] }, property, null, null), { now: '19 años', where: 'Desde siempre' });
  assert.match(livesIn('Personaje', 'Nora'), /Personaje/);
  assert.match(livesIn(null, 'Nora'), /Nora/);
});
