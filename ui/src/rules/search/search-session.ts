// Plain TypeScript, no framework: the search of the open work (P24) as both apps hold it. What is on the page, when a search
// starts, the pages of results, going through them and asking again about one. Who draws it listens.
import type { SearchArea, SearchRecheck, SearchReport, SearchResult } from '../../engine/bindings';
import { PAGE, type Verdict, firstLists, listKey, listOf, listed, positionOf, replaced, totalOf, verdictOf } from './search';

/** How long after the last key a search starts, and how long it takes before «Buscando» is shown. */
const PAUSE_MS = 400;
const SLOW_MS = 200;

/** A search that answered: the words it looked for and what it found. */
export interface Answer {
  readonly words: string;
  readonly report: SearchReport;
}

/** One page of the results of a place, of one of its groups or of the whole filter. */
export interface SearchAsk {
  readonly area: SearchArea | null;
  readonly group: string | null;
  readonly offset: number;
}

/** What the app does for the search of one work. */
export interface SearchPorts {
  /** Whether a search may start: false while what the author typed cannot be saved. */
  ready?(): Promise<boolean>;
  search(words: string): Promise<SearchReport | null>;
  page(words: string, ask: SearchAsk): Promise<{ readonly results: readonly SearchResult[] }>;
  recheck(words: string, result: SearchResult): Promise<SearchRecheck>;
}

export interface SearchState {
  /** The words in the field. */
  readonly words: string;
  readonly filter: SearchArea | null;
  readonly answer: Answer | null;
  /** A search has taken long enough to say so. */
  readonly searching: boolean;
  readonly failed: boolean;
  readonly lists: ReadonlyMap<string, readonly SearchResult[]>;
  /** The folded groups that are open, by their key. */
  readonly open: ReadonlySet<string>;
  readonly picked: number | null;
  readonly removed: ReadonlySet<number>;
  readonly verdicts: ReadonlyMap<number, Verdict>;
}

/** What goes when the answer on screen does. */
const NOTHING_FOUND = { answer: null, lists: new Map(), open: new Set<string>(), picked: null, removed: new Set<number>(), verdicts: new Map() } as const;
export const NO_SEARCH: SearchState = { ...NOTHING_FOUND, words: '', filter: null, searching: false, failed: false };

export class SearchSession<State extends SearchState = SearchState> {
  private readonly listeners = new Set<() => void>();
  private pause: ReturnType<typeof setTimeout> | undefined;
  private latest = 0;
  /** Told when the answer on screen is replaced or forgotten, for what an app keeps beside it. */
  onDrop: () => void = () => undefined;

  protected state: State;
  /** Those of the work that is open; none without one. */
  ports: () => SearchPorts | null;
  /** What an app's own state loses with the answer. */
  private readonly dropped: Partial<State>;

  constructor(state: State, ports: () => SearchPorts | null, dropped: Partial<State> = {}) {
    this.state = state;
    this.ports = ports;
    this.dropped = dropped;
  }

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  };

  readonly get = (): State => this.state;

  protected set(patch: Partial<State> | Partial<SearchState>): void {
    this.state = { ...this.state, ...patch };
    for (const listener of this.listeners) listener();
  }

  /** Forgets the search of another work. Nothing is announced: whoever asks reads the new state. */
  protected restart(state: State): void {
    this.stop();
    this.latest += 1;
    this.state = state;
  }

  /** The search that waits for the author to stop writing does not start. */
  stop(): void {
    clearTimeout(this.pause);
  }

  /** The results the page lists, in order. */
  listed(state: State = this.state): readonly SearchResult[] {
    return state.answer ? listed(state.answer.report, state.filter, state) : [];
  }

  /** The results of one list that are still on it. */
  resultsOf(key: string, state: State = this.state): readonly SearchResult[] {
    return (state.lists.get(key) ?? []).filter((result) => !state.removed.has(result.ordinal));
  }

  /** How many of one list have not been asked for yet, at most one page of them. */
  restOf(key: string, count: number, state: State = this.state): number {
    return Math.min(PAGE, count - (state.lists.get(key)?.length ?? 0));
  }

  /** Puts `words` in the field without searching them yet. */
  write(words: string): void {
    this.set({ words });
  }

  /** What the author writes: the search starts when they stop. */
  type(words: string): void {
    this.write(words);
    this.stop();
    if (words.trim() === '') void this.run();
    else this.pause = setTimeout(() => void this.run(), PAUSE_MS);
  }

  /** Searches at once `words`, when they were not searched yet. */
  async enter(words = this.state.words): Promise<void> {
    this.stop();
    this.write(words);
    if (this.state.answer?.words !== words || this.state.failed) await this.run();
  }

  async run(): Promise<void> {
    this.stop();
    const words = this.state.words;
    const turn = ++this.latest;
    const ports = this.ports();
    this.set({ failed: false });
    if (!ports || words.trim() === '') return this.drop({ searching: false });
    const slow = setTimeout(() => turn === this.latest && this.set({ searching: true }), SLOW_MS);
    try {
      if (ports.ready && !(await ports.ready())) return;
      const report = await ports.search(words);
      if (report && turn === this.latest) this.drop({ lists: firstLists(report), answer: { words, report } });
    } catch {
      if (turn === this.latest) this.drop({ failed: true });
    } finally {
      clearTimeout(slow);
      if (turn === this.latest) this.set({ searching: false });
    }
  }

  /** Empties what hangs from the answer, and puts `next` in its place. */
  private drop(next: Partial<SearchState>): void {
    this.onDrop();
    this.set({ ...NOTHING_FOUND, ...this.dropped, ...next });
  }

  filterBy(filter: SearchArea | null): void {
    this.set({ filter });
  }

  choose(ordinal: number | null): void {
    this.set({ picked: ordinal });
  }

  /** «Quitar de la lista»: the next one takes its place. */
  remove(ordinal: number): void {
    const rows = this.listed();
    const at = rows.findIndex((result) => result.ordinal === ordinal);
    const next = rows[at + 1] ?? rows[at - 1];
    this.set({ removed: new Set([...this.state.removed, ordinal]), picked: next?.ordinal ?? null });
  }

  /** Opens or folds a group; the first time it opens, its first results come. */
  async toggle(area: SearchArea, group: string): Promise<void> {
    const key = listKey(area, group);
    const open = new Set(this.state.open);
    const folded = open.delete(key);
    this.set({ open: folded ? open : open.add(key) });
    if (!folded && !this.state.lists.has(key)) await this.more(area, group);
  }

  /** Fifty more of a place or of one of its groups. */
  async more(area: SearchArea, group: string | null): Promise<void> {
    const { answer } = this.state;
    const ports = this.ports();
    if (!answer || !ports) return;
    const key = listKey(area, group);
    const held = this.state.lists.get(key) ?? [];
    try {
      const page = await ports.page(answer.words, { area, group, offset: held.length });
      if (this.state.answer === answer) this.set({ lists: new Map(this.state.lists).set(key, [...held, ...page.results]) });
    } catch {
      if (this.state.answer === answer) this.drop({ failed: true });
    }
  }

  /** The result of the filter `delta` places from the one at `ordinal`, listed and chosen; null past either end. */
  async stepFrom(ordinal: number, delta: number): Promise<SearchResult | null> {
    const { answer, filter } = this.state;
    const ports = this.ports();
    if (!answer || !ports) return null;
    const at = positionOf(answer.report.counts, filter, ordinal) + delta;
    if (at < 0 || at >= totalOf(answer.report.counts, filter)) return null;
    const page = await ports.page(answer.words, { area: filter, group: null, offset: at }).catch(() => null);
    const found = page?.results[0];
    if (!found || this.state.answer !== answer) return null;
    await this.bringIn(found);
    this.choose(found.ordinal);
    return found;
  }

  /** Has `result` in its list, opening the group it folds under. */
  private async bringIn(result: SearchResult): Promise<void> {
    const { answer } = this.state;
    if (!answer) return;
    const { area, group, count } = listOf(answer.report, result);
    const key = listKey(area, group);
    if (group !== null) this.set({ open: new Set([...this.state.open, key]) });
    const has = (): boolean => (this.state.lists.get(key) ?? []).some((one) => one.ordinal === result.ordinal);
    while (!has() && this.restOf(key, count) > 0 && !this.state.failed) await this.more(area, group);
  }

  /**
   * Asks again about a result: the same words in a new sentence take its place; otherwise it says what became of it and answers
   * null. One that cannot be asked about is answered as it was.
   */
  async recheck(result: SearchResult): Promise<SearchResult | null> {
    const { answer } = this.state;
    const ports = this.ports();
    if (!answer || !ports) return null;
    let found: SearchRecheck;
    try {
      found = await ports.recheck(answer.words, result);
    } catch {
      return result;
    }
    return this.state.answer === answer ? this.judge(result.ordinal, found) : null;
  }

  private judge(ordinal: number, found: SearchRecheck): SearchResult | null {
    const verdicts = new Map(this.state.verdicts);
    if (found.state !== 'same' && found.state !== 'changed') {
      this.set({ verdicts: verdicts.set(ordinal, verdictOf(found)) });
      return null;
    }
    const next = { ...found.result, ordinal };
    verdicts.delete(ordinal);
    this.set({ lists: replaced(this.state.lists, next), verdicts });
    return next;
  }
}
