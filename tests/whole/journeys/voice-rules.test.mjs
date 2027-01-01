// Tu voz (P14): a passage whose sentence changed says the day of the author's own calendar, not the one of UTC, and the passages
// marked «Esto es» go from the last one marked to the first.
// The rule is plain TypeScript with no framework, so it is run as it is, in the time zone of an author in Madrid.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

process.env.TZ = 'Europe/Madrid';
const { changedOn, movedTraits, newestFirst, placeState } = await import('../../../ui/src/rules/voice/voice.ts');

const moved = (moment) => ({ at: Date.parse(moment) / 1000, sentence: null });

test('voice-day · a part changed after midnight says the day it was for her, in winter and in summer', () => {
  assert.equal(changedOn(moved('2026-12-14T00:30:00+01:00'), 2026), 'esta frase cambió el 14 dic');
  assert.equal(changedOn(moved('2026-07-04T01:30:00+02:00'), 2026), 'esta frase cambió el 4 jul');
  assert.equal(changedOn(moved('2026-12-14T23:30:00+01:00'), 2026), 'esta frase cambió el 14 dic');
});

test('voice-day · the year is said only when it is another one, and the night of New Year is of the new one', () => {
  assert.equal(changedOn(moved('2026-01-01T00:30:00+01:00'), 2026), 'esta frase cambió el 1 ene');
  assert.equal(changedOn(moved('2025-12-31T23:30:00+01:00'), 2026), 'esta frase cambió el 31 dic 2025');
});

test('voice-passages · the last marked goes first: by its day, and within a day the one written last', () => {
  // The file has them as they were added, and a day may be in the author's own words.
  const dates = ['2026-12-02', '15 a 17 nov 2026', '2026-12-13', '3 ene 2027', 'aquel verano', '2026-12-13'];
  const shown = newestFirst(dates.map((date) => ({ date })));
  assert.deepEqual(shown.map(({ passage }) => passage.date), ['3 ene 2027', '2026-12-13', '2026-12-13', '2026-12-02', '15 a 17 nov 2026', 'aquel verano']);
  // Each keeps its place in the file, which is how it is named to change it or take it away.
  assert.deepEqual(shown.map(({ index }) => index), [3, 5, 2, 0, 1, 4]);
});

const listed = (...lines) => lines.map((stamp) => ({ stamp }));

test('voice-place · the traits that changed place are told by what they say, and by which of those that say the same', () => {
  const moved = (before, after) => [...movedTraits(listed(...before), listed(...after))];
  assert.deepEqual(moved(['a', 'b', 'c'], ['b', 'c', 'a']), [[0, 2], [1, 0], [2, 1]]);
  assert.deepEqual(moved(['a', 'b', 'c'], ['b', 'c']), [[1, 0], [2, 1]]);
  assert.deepEqual(moved(['a', 'b'], ['a', 'a', 'b']), [[1, 2]]);
  assert.deepEqual(moved(['a', 'b'], ['a', 'b, written or renamed']), []);
});

test('voice-place · what stands beside where a passage is from agrees with the noun of its part', () => {
  assert.equal(placeState({ published: 'feminine', approved: null }), 'publicada');
  assert.equal(placeState({ published: 'masculine', approved: null }), 'publicado');
  assert.equal(placeState({ published: null, approved: 'masculine' }), 'aprobado');
  assert.equal(placeState({ published: null, approved: null }), null);
  assert.equal(placeState(null), null);
});
