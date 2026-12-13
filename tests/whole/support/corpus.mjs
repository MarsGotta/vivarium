// The Spanish round-trip corpus (fixtures/round-trip-corpus), installed in Tidewater as episode 9.
import assert from 'node:assert/strict';
import { makeSpace } from './space.mjs';
import { expandAll, openWork } from './ui.mjs';

export const CORPUS = 'tidewater/branches/ep9-round-trip';
export const CORPUS_CHAPTER = `${CORPUS}/ch-01-casos`;

/** Every branch file of the corpus, in the order the navigator lists them. */
export const CORPUS_FILES = [
  `${CORPUS}/branch.md`,
  `${CORPUS_CHAPTER}/branch.md`,
  ...[1, 2, 3, 4, 5, 6, 7].map((n) => `${CORPUS_CHAPTER}/part-${n}.md`),
];

export function makeCorpusSpace() {
  return makeSpace({ additions: [['round-trip-corpus/ep9-round-trip', CORPUS]] });
}

/**
 * Opens the work and returns the navigator's row index of each corpus branch: episode 9, its
 * chapter 1 and the chapter's seven parts. Fails when any of them is missing from the navigator.
 */
export async function corpusRows(browser, { open = true } = {}) {
  if (open) await openWork(browser);
  const rows = await expandAll(browser);
  const listing = rows.map((r) => r.text).join(' | ');
  const episode = rows.findIndex((r) => r.label.includes('Ida y vuelta'));
  assert.notEqual(episode, -1, `the navigator lists no episode "Ida y vuelta" for the corpus: ${listing}`);
  assert.ok(rows[episode + 1]?.label.includes('Casos'), `the corpus episode holds its chapter "Casos": ${listing}`);
  const parts = [];
  for (let i = episode + 2; i < rows.length && rows[i].x > rows[episode + 1].x; i++) parts.push(i);
  assert.equal(parts.length, 7, `the corpus chapter should list its 7 parts, the navigator shows: ${listing}`);
  return [episode, episode + 1, ...parts];
}
