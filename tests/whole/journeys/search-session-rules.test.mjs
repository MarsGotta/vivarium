// The search of the open work as both apps hold it (P24, E92); no window.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { NO_SEARCH, SearchSession } = await import('../../../ui/src/rules/search/search-session.ts');

const result = (ordinal) => ({ ordinal, place: { area: 'notebook' }, text: 'La barca' });
const results = [result(0), result(1)];
const report = { counts: { total: 2, branches: 0, roots: 0, tree: 0, notebook: 2, material: 0, conversations: 0 }, areas: [{ area: 'notebook', count: 2, groups: [], results }], words: [], unread: [] };

function session(over = {}) {
  const ports = {
    search: async () => report,
    page: async (_words, { offset }) => ({ results: results.slice(offset) }),
    recheck: async () => ({ state: 'gone' }),
    ...over,
  };
  return new SearchSession(NO_SEARCH, () => ports);
}

test('nothing is searched while what she typed cannot be saved', async () => {
  let searched = 0;
  const one = session({ ready: async () => false, search: async () => (searched += 1, report) });
  await one.enter('barca');
  assert.equal(searched, 0);
  assert.equal(one.get().answer, null);
  assert.equal(one.get().searching, false);
});

test('E92 · she goes through the results, takes one off and asks about another', async () => {
  const one = session();
  await one.enter('barca');
  assert.deepEqual(one.listed().map((row) => row.ordinal), [0, 1]);
  assert.equal((await one.stepFrom(0, 1)).ordinal, 1);
  assert.equal(await one.stepFrom(1, 1), null);
  assert.equal(await one.recheck(results[1]), null);
  assert.equal(one.get().verdicts.get(1), 'gone');
  one.remove(1);
  assert.deepEqual(one.listed().map((row) => row.ordinal), [0]);
  assert.equal(one.get().picked, 0);
});

test('a result that cannot be asked about is answered as it was, and a search that fails leaves nothing', async () => {
  const one = session({ recheck: async () => Promise.reject(new Error('no')) });
  await one.enter('barca');
  assert.equal(await one.recheck(results[0]), results[0]);
  one.ports = () => ({ search: async () => Promise.reject(new Error('no')) });
  await one.enter('otra');
  assert.equal(one.get().failed, true);
  assert.equal(one.get().answer, null);
});
