import type { SpellingCheck, SpellingParagraph, SpellingResult, SpellingSettings } from '@engine/bindings';

import { summaryLine } from '../src/model/check';
import { SPELLING_BATCH, SpellingDriver, misspeltRows, spellingLine, type SpellingEnginePort, type SpellingPagePort, type SpellingState } from '../src/model/spelling';
import { outcomeOf } from '../src/lib/review-bridge';
import checkJson from './payloads/spelling/check.json';

// What the bridge answers for the fixture's paragraphs, recorded on the simulator with iOS's own checker (`src/e2e/spelling-proof.ts`).
const recorded = JSON.parse(JSON.stringify(checkJson)) as SpellingCheck;

const on: SpellingSettings = { enabled: true, words: [], normDisabled: [] };

/** An engine that marks every word «mal…» and reports the context the test says. */
function engine(options: { settings?: SpellingSettings | null; contexts?: string[]; enabled?: boolean } = {}) {
  const calls: SpellingParagraph[][] = [];
  const contexts = options.contexts ?? ['one'];
  const port: SpellingEnginePort = {
    settings: () => (options.settings === undefined ? on : options.settings),
    check: (paragraphs) => {
      calls.push(paragraphs);
      const results: SpellingResult[] = paragraphs.map(({ id, text }) => {
        const at = text.indexOf('mal');
        return { id, ranges: at < 0 ? [] : [{ start: at, end: at + 4, word: text.slice(at, at + 4) }] };
      });
      const context = contexts[Math.min(calls.length - 1, contexts.length - 1)] as string;
      return { context, enabled: options.enabled ?? true, results };
    },
  };
  return { port, calls };
}

/** A page whose text is the paragraphs given; it records what it was asked and what it drew. */
function page(texts: Record<string, string>, drawn = true) {
  const asked: boolean[] = [];
  const shown: { token: number; whole: boolean; results: SpellingResult[] }[] = [];
  const port: SpellingPagePort = {
    paragraphs: (whole) => {
      asked.push(whole);
      return Promise.resolve({ token: asked.length, whole, paragraphs: Object.entries(texts).map(([id, text]) => ({ id, text })) });
    },
    show: (token, whole, results) => {
      shown.push({ token, whole, results });
      const words = results.flatMap((result) => result.ranges.map((range) => range.word));
      return Promise.resolve({ drawn, count: words.length, words });
    },
  };
  return { port, asked, shown };
}

function run(driver: SpellingDriver) {
  return driver.run({ aborted: false });
}

describe('the spelling check, in the order the desktop does it', () => {
  it('checks the whole text the first time and draws what the engine marked', async () => {
    const states: SpellingState[] = [];
    const { port: e, calls } = engine();
    const { port: p, asked, shown } = page({ a: 'una cosa mala', b: 'todo bien', c: '   ' });
    await run(new SpellingDriver(e, p, (state) => states.push(state)));
    expect(asked).toEqual([true]);
    // The paragraph with no words is never sent to the checker.
    expect(calls.flat().map((paragraph) => paragraph.id)).toEqual(['a', 'b']);
    expect(shown).toHaveLength(1);
    expect(shown[0]?.whole).toBe(true);
    expect(states).toEqual([{ count: 1, words: ['mala'] }]);
  });

  it('sends the paragraphs in batches of eight, and asks again only for what changed once the context holds', async () => {
    const texts = Object.fromEntries(Array.from({ length: 19 }, (_unused, n) => [`p${n}`, 'bien']));
    const { port: e, calls } = engine();
    const { port: p, asked } = page(texts);
    const driver = new SpellingDriver(e, p, () => undefined);
    await run(driver);
    expect(calls.map((batch) => batch.length)).toEqual([SPELLING_BATCH, SPELLING_BATCH, 3]);
    await run(driver);
    expect(asked).toEqual([true, false]);
  });

  it('checks the whole text again when the dictionary changed between two batches', async () => {
    const texts = Object.fromEntries(Array.from({ length: 10 }, (_unused, n) => [`p${n}`, 'una mala']));
    const { port: e, calls } = engine({ contexts: ['one', 'two', 'two', 'two'] });
    const { port: p, shown } = page(texts);
    await run(new SpellingDriver(e, p, () => undefined));
    // The first attempt mixed two contexts, so nothing was drawn from it; the second drew every paragraph from one.
    expect(shown).toHaveLength(1);
    expect(shown[0]?.results).toHaveLength(10);
    expect(calls.length).toBeGreaterThan(2);
  });

  it('forgets what was drawn when the dictionary changes, and checks the whole text', async () => {
    const { port: e } = engine();
    const { port: p, asked } = page({ a: 'una mala' });
    const driver = new SpellingDriver(e, p, () => undefined);
    await run(driver);
    driver.forget();
    await run(driver);
    expect(asked).toEqual([true, true]);
  });

  it('clears the marks and says «off» when she turned spelling off, and leaves the checker alone', async () => {
    const states: SpellingState[] = [];
    const { port: e, calls } = engine();
    const { port: p, shown } = page({ a: 'una mala' });
    const driver = new SpellingDriver(e, p, (state) => states.push(state));
    await run(driver);
    const off: SpellingEnginePort = { settings: () => ({ ...on, enabled: false }), check: e.check };
    const later = new SpellingDriver(off, p, (state) => states.push(state));
    await run(later);
    expect(states.at(-1)).toEqual({ count: 'off', words: [] });
    expect(calls).toHaveLength(1);
    expect(shown).toHaveLength(1);
    // After marks were drawn, turning it off draws them away.
    const marked = new SpellingDriver({ settings: () => on, check: e.check }, p, () => undefined);
    await run(marked);
    expect(shown).toHaveLength(2);
    const switching = { enabled: true };
    const toggled = new SpellingDriver({ settings: () => ({ ...on, enabled: switching.enabled }), check: e.check }, p, (state) => states.push(state));
    await run(toggled);
    switching.enabled = false;
    await run(toggled);
    expect(shown.at(-1)).toEqual({ token: expect.any(Number), whole: true, results: [] });
    expect(states.at(-1)).toEqual({ count: 'off', words: [] });
  });

  it('says «unavailable» when the engine cannot answer, never an empty check', async () => {
    const states: SpellingState[] = [];
    const { port: p, shown } = page({ a: 'una mala' });
    await run(new SpellingDriver({ settings: () => on, check: () => null }, p, (state) => states.push(state)));
    expect(states).toEqual([{ count: 'unavailable', words: [] }]);
    expect(shown).toHaveLength(0);
    const unread = new SpellingDriver({ settings: () => null, check: () => null }, p, (state) => states.push(state));
    await run(unread);
    expect(states.at(-1)).toEqual({ count: 'unavailable', words: [] });
  });

  it('draws nothing and counts nothing when the text moved on while the engine answered', async () => {
    const states: SpellingState[] = [];
    const { port: e } = engine();
    const { port: p } = page({ a: 'una mala' }, false);
    await run(new SpellingDriver(e, p, (state) => states.push(state)));
    expect(states).toEqual([]);
  });

  it('stops quietly when typing resumed', async () => {
    const states: SpellingState[] = [];
    const { port: e, calls } = engine();
    const { port: p, shown } = page({ a: 'una mala' });
    await new SpellingDriver(e, p, (state) => states.push(state)).run({ aborted: true });
    expect(calls).toHaveLength(0);
    expect(shown).toHaveLength(0);
    expect(states).toEqual([]);
  });
});

describe('what the screen says of the misspellings', () => {
  it('says «1 falta» and «N faltas», and nothing when there is none or the check is off', () => {
    expect(spellingLine(1)).toBe('1 falta');
    expect(spellingLine(3)).toBe('3 faltas');
    expect(spellingLine(0)).toBeNull();
    expect(spellingLine('off')).toBeNull();
    expect(spellingLine('unavailable')).toBeNull();
    expect(spellingLine(null)).toBeNull();
  });

  it('opens the first sentence of Comprobar with the faltas, as the board writes it', () => {
    const slips = [{ kind: 'dash' }, { kind: 'dash' }] as unknown as Parameters<typeof summaryLine>[0]["slips"];
    const names = [{ word: 'Ris', count: 2, block: 0, rootId: null, rootName: null }];
    expect(summaryLine({ spelling: 3, slips, names })).toBe('3 faltas, 2 avisos de norma (raya de diálogo) y un nombre que parece de raíz: «Ris».');
    expect(summaryLine({ spelling: 1, slips: [], names: [] })).toBe('1 falta.');
    expect(summaryLine({ spelling: null, slips: [], names: [] })).toBe('Todo en orden.');
  });

  it('lists each marked word once, with how many times, and the mark «Ir a la falta» goes to', () => {
    expect(misspeltRows(['tristesa', 'queria', 'Tristesa', 'tormneta'])).toEqual([
      { word: 'tristesa', times: 2, index: 0 },
      { word: 'queria', times: 1, index: 1 },
      { word: 'tormneta', times: 1, index: 3 },
    ]);
    expect(misspeltRows([])).toEqual([]);
  });
});

describe('the answer iOS gave on the simulator', () => {
  it('has the desktop’s shape: ids, UTF-16 ranges and the words they cover', () => {
    expect(typeof recorded.context).toBe('string');
    expect(recorded.enabled).toBe(true);
    const marked = recorded.results.flatMap((result) => result.ranges.map((range) => range.word));
    expect(marked.length).toBeGreaterThan(0);
    for (const result of recorded.results) {
      expect(typeof result.id).toBe('string');
      for (const range of result.ranges) {
        expect(range.end).toBeGreaterThan(range.start);
        expect(Number.isInteger(range.start)).toBe(true);
      }
    }
  });

  it('is read as a done answer of the bridge, and a failed one is a failure', () => {
    const done = outcomeOf<SpellingCheck>({ tag: 'Done', inner: { json: JSON.stringify(recorded) } });
    expect(done.kind === 'done' && done.value.context).toBe(recorded.context);
    expect(outcomeOf({ tag: 'Failed', inner: { detail: 'the iOS Spanish spelling dictionary is unavailable' } })).toEqual({
      kind: 'failed',
      detail: 'the iOS Spanish spelling dictionary is unavailable',
    });
  });
});
