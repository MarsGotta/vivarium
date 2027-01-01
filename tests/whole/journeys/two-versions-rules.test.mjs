// What differs between two versions of a passage and what is said of an answer, for the Mac and the phone alike. Plain
// TypeScript with no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { answeredOf, answeredWords, asksAgain, differing, keepsBoth, versionPlaces } = await import('../../../ui/src/rules/writing/two-versions.ts');

const marked = (first, second) => differing(first, second).map((spans, at) => spans.map(({ from, to }) => [first, second][at].slice(from, to)));

test('E124 · a new clause is marked from its comma, and a new sentence without what closes the one before', () => {
  assert.deepEqual(
    marked('Nora counted the boats, which rocked against the quay.', 'Nora counted the boats. Iris had already gone home.'),
    [[', which rocked against the quay.'], ['Iris had already gone home.']],
  );
});

test('E124 · words are never cut, accents included, and the space before a new word is marked with it', () => {
  assert.deepEqual(marked('La canción sonó.', 'La cancíon sonó.'), [[' canción'], [' cancíon']]);
  assert.deepEqual(marked('She took the boat.', 'She took the old boat.'), [[], [' old']]);
  assert.deepEqual(marked('cafe\u0301 solo', 'café solo'), [['cafe\u0301'], ['café']]);
  assert.deepEqual(marked('Same words.', 'Same words.'), [[], []]);
  assert.deepEqual(marked('', 'All new.'), [[], ['All new.']]);
});

test('E124 · little that stays between two changes reads as changed', () => {
  assert.deepEqual(marked('One red boat left.', 'Two big boat came.')[1], ['Two big boat came.']);
});

test('E124 · a very long passage is marked without stalling', () => {
  const words = (seed) => Array.from({ length: 30_000 }, (_, at) => `w${(at * seed) % 97}`).join(' ');
  const [first, second] = [words(3), words(5)];
  const started = Date.now();
  differing(first, second);
  assert.ok(Date.now() - started < 2000);
});

const question = (over) => ({ device: 'iPhone', mineDevice: null, fileHoldsSecond: false, both: true, hereAt: 1_800_000_000, at: 1_800_000_000, places: [{ from: 1, to: 2, first: [], second: [], written: false }], ...over });

test('E124 · the notice says which she stays with, and that both are there when she had written in the passage', () => {
  assert.equal(answeredWords(question(), 'mine'), 'Sigues con la de este Mac. La otra está en Versiones');
  assert.equal(answeredWords(question(), 'theirs'), 'Sigues con la del iPhone. La otra está en Versiones');
  assert.equal(answeredWords(question(), 'both'), 'Están las dos, una detrás de otra');
  const written = question({ places: [{ from: 1, to: 2, first: [], second: [], written: true }] });
  assert.equal(answeredWords(written, 'theirs'), 'Están las dos, una detrás de otra');
  assert.equal(answeredWords(written, 'mine'), 'Sigues con la de este Mac. La otra está en Versiones');
});

test('E124 · on a third device both boxes have the name of a device', () => {
  const [place] = versionPlaces(question({ mineDevice: 'iPad' }), 'Mac', 1_800_000_000);
  assert.deepEqual(place.boxes.map((box) => [box.name, box.icon]), [['iPad', 'tablet'], ['iPhone', 'smartphone']]);
  assert.equal(versionPlaces(question(), 'iPhone', 1_800_000_000)[0].boxes[0].name, 'Este iPhone');
});

test('E124 · Versiones is only promised for what was drawn in a text, and what she eliminates is said as any deletion', () => {
  assert.equal(answeredWords(question({ places: [] }), 'mine'), 'Sigues con la de este Mac');
  const part = { name: null, label: 'Parte (III)', level: { gender: 'feminine' } };
  assert.equal(answeredWords(question({ places: [] }), 'remove', part), 'Parte (III) eliminada');
  assert.equal(answeredWords(question({ places: [] }), 'keep'), null);
});

test('E124 · «Dejar las dos» stands unless the question says both cannot stay', () => {
  assert.equal(keepsBoth(question()), true);
  assert.equal(keepsBoth(question({ both: false })), false);
});

test('E124 · a new question about the same file stops «Deshacer» of the answer before it', () => {
  const [first, other, second] = ['q1', 'q2', 'q3'].map((id) => ({ ...question(), id, path: id === 'q2' ? 'w/b.md' : 'w/a.md' }));
  const answered = answeredOf(first, [first, other]);
  assert.equal(asksAgain(answered, [first, other]), false);
  assert.equal(asksAgain(answered, [other, second]), true);
});

test('E124 · the box of a version without the passage says so', () => {
  const [place] = versionPlaces(question(), 'Mac', 1_800_000_000);
  assert.deepEqual(place.boxes.map((box) => [box.blocks.length, box.none]), [[0, 'Aquí no está este pasaje.'], [0, 'Aquí no está este pasaje.']]);
});
