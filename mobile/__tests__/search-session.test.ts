// E98 with E86, E91, E92 and E97 on a touch screen: what the phone's search holds, by the same rules as the Mac's.
import type { SearchReport, SearchResult } from '@engine/bindings';

import { SearchSession, type SearchPorts } from '../src/features/search/search-model';

const result = (ordinal: number, text = 'Nora left the radio on.'): SearchResult =>
  ({
    ordinal,
    place: { area: 'branches', branchId: `branches/part-${ordinal}.md`, label: 'Part', short: 'Part', parentLabel: null, groupId: 'g', groupLabel: 'First', groupTitle: null, status: 'draft' },
    at: { kind: 'block', id: 'b0', index: 0, offset: 0 },
    section: null,
    text,
    matches: [{ start: 15, end: 20 }],
    before: null,
    after: null,
  }) as unknown as SearchResult;

const report = (results: SearchResult[]): SearchReport =>
  ({
    counts: { total: results.length, branches: results.length, roots: 0, tree: 0, notebook: 0, conversations: 0 },
    areas: [{ area: 'branches', count: results.length, groups: [], results }],
    words: [],
    unread: [],
  }) as unknown as SearchReport;

function ports(over: Partial<SearchPorts> = {}): SearchPorts & { kept: string[] } {
  const kept: string[] = [];
  const found = [result(0), result(1)];
  return {
    kept,
    searchWork: async () => JSON.stringify(report(found)),
    searchPage: async (_work, _text, _area, _group, offset) => JSON.stringify({ total: found.length, results: found.slice(offset, offset + 50) }),
    searchRecheck: async () => JSON.stringify({ state: 'same', result: found[0] }),
    recentSearches: () => JSON.stringify(kept),
    rememberSearch: (_work, text) => {
      kept.unshift(text);
      return JSON.stringify(kept);
    },
    forgetSearches: () => void kept.splice(0),
    ...over,
  };
}

function session(over: Partial<SearchPorts> = {}) {
  const held = ports(over);
  const one = new SearchSession();
  one.use('tidewater', held);
  return { one, held };
}

afterEach(() => void jest.useRealTimers());

test('searches when she stops writing, and says «Buscando» only after 200 ms', async () => {
  jest.useFakeTimers();
  let answer: (json: string) => void = () => undefined;
  const searchWork = jest.fn(() => new Promise<string>((done) => void (answer = done)));
  const { one } = session({ searchWork });

  one.type('radi');
  one.type('radio');
  await jest.advanceTimersByTimeAsync(400);
  expect(searchWork.mock.calls).toEqual([['tidewater', 'radio']]);
  expect(one.get().searching).toBe(false);

  await jest.advanceTimersByTimeAsync(200);
  expect(one.get().searching).toBe(true);
  answer(JSON.stringify(report([result(0)])));
  await jest.advanceTimersByTimeAsync(0);
  expect(one.get().searching).toBe(false);
  expect(one.listed().map((row) => row.ordinal)).toEqual([0]);
});

test('keeps the word, the filter, the choice and the heights while she is at a result, and steps through them', async () => {
  const { one, held } = session();
  const opened: number[] = [];
  one.opener = (found) => void opened.push(found.ordinal);
  await one.enter('radio');
  one.filterBy('branches');
  one.scroll.set('', 320);

  one.openResult(one.listed()[0]!);
  expect(one.positionOfTrip()).toEqual({ words: 'radio', at: 1, total: 2 });
  const next = await one.step(1);
  if (next) one.openResult(next);

  expect(opened).toEqual([0, 1]);
  expect(await one.step(1)).toBeNull();
  expect(one.get()).toMatchObject({ words: 'radio', filter: 'branches', picked: 1 });
  expect(one.scroll.get('')).toBe(320);
  expect(held.kept[0]).toBe('radio');
  one.leave();
  expect(one.get().trip).toBeNull();
});

test('says what became of a sentence that changed, and takes it off the list when she asks', async () => {
  let state: object = { state: 'noLongerSays' };
  const { one } = session({ searchRecheck: async () => JSON.stringify(state) });
  await one.enter('radio');

  await one.recheck(one.listed()[0]!);
  expect(one.get().verdicts.get(0)).toBe('changed');
  state = { state: 'gone' };
  await one.recheck(one.listed()[1]!);
  expect(one.get().verdicts.get(1)).toBe('gone');

  one.remove(0);
  expect(one.listed().map((row) => row.ordinal)).toEqual([1]);
});

test('a search that fails keeps the word, and another tree forgets the one before', async () => {
  const { one } = session({ searchWork: async () => Promise.reject(new Error('no')) });
  await one.enter('radio');
  expect(one.get()).toMatchObject({ failed: true, words: 'radio', answer: null });

  one.use('mareas', ports());
  expect(one.get()).toMatchObject({ words: '', failed: false, recent: [] });
});

it('opens the place of the result before once more: another trip to the same place', () => {
  const session = new SearchSession();
  const result = { ordinal: 3 } as never;
  session.travel(result);
  const first = session.get().trip;
  session.travel(result);
  expect(session.get().trip).toEqual(first);
  expect(session.get().trip).not.toBe(first);
});
