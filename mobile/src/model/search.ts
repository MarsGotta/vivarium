// The search of the open work (P24) on this device: what the Mac's `search.store.ts` holds, with the same rules
// (`ui/src/rules/search.ts`), and nothing of any framework. It lives beside the screens, so the page comes back as she left it.
import type { SearchArea, SearchRecheck, SearchReport, SearchResult } from '@engine/bindings';

import { PAGE, type Verdict, firstLists, listKey, listOf, listed, positionOf, replaced, totalOf, verdictOf } from '@ui/rules/search';

/** How long after her last key a search starts, and how long it takes before «Buscando» is shown. */
const PAUSE_MS = 400;
const SLOW_MS = 200;

/** What the bridge does for the search, as JSON text: the methods of `Space`. */
export interface SearchPorts {
  searchWork(workId: string, text: string): Promise<string>;
  searchPage(workId: string, text: string, area: string | undefined, group: string | undefined, offset: number): Promise<string>;
  searchRecheck(workId: string, text: string, result: string): Promise<string>;
  recentSearches(workId: string): string;
  rememberSearch(workId: string, text: string): string;
  forgetSearches(workId: string): void;
}

export interface Answer {
  readonly words: string;
  readonly report: SearchReport;
}

/** A folded place the iPhone shows as a list of its own (Cientos). */
export interface Inside {
  readonly area: SearchArea;
  readonly group: string;
  readonly title: string;
}

/** Where she was when she pressed the magnifier: what the page's back button says and where it goes. */
export interface Origin {
  readonly label: string;
  readonly pathname: string;
  readonly params?: Readonly<Record<string, string>>;
}

export interface SearchState {
  readonly words: string;
  readonly filter: SearchArea | null;
  readonly answer: Answer | null;
  readonly searching: boolean;
  readonly failed: boolean;
  readonly lists: ReadonlyMap<string, readonly SearchResult[]>;
  readonly open: ReadonlySet<string>;
  readonly picked: number | null;
  readonly removed: ReadonlySet<number>;
  readonly verdicts: ReadonlyMap<number, Verdict>;
  readonly recent: readonly string[];
  /** The result she opened, while the search is on: the strip stands on its place. */
  readonly trip: SearchResult | null;
  readonly inside: Inside | null;
  /** The result whose sheet is out on the iPhone. */
  readonly sheet: number | null;
  readonly origin: Origin | null;
}

const NOTHING = { answer: null, lists: new Map(), open: new Set<string>(), picked: null, removed: new Set<number>(), verdicts: new Map(), trip: null, inside: null, sheet: null } as const;
const EMPTY: SearchState = { ...NOTHING, words: '', filter: null, searching: false, failed: false, recent: [], origin: null };

export class SearchSession {
  private state: SearchState = EMPTY;
  private readonly listeners = new Set<() => void>();
  private ports: SearchPorts | null = null;
  private work = '';
  private pause: ReturnType<typeof setTimeout> | undefined;
  private latest = 0;
  /** Opens the screen a result is read in, set by whoever knows the tree. */
  opener: (result: SearchResult) => void = () => undefined;
  /** How far down each list she was: the page (`''`) and the list of each place opened on its own. */
  readonly scroll = new Map<string, number>();

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => void this.listeners.delete(listener);
  };

  readonly get = (): SearchState => this.state;

  private set(patch: Partial<SearchState>): void {
    this.state = { ...this.state, ...patch };
    for (const listener of this.listeners) listener();
  }

  /** For the screenshot build alone (`src/e2e/search.ts`): the next searches never answer, or fail. */
  stub: ((workId: string, text: string) => Promise<string>) | null = null;

  /** The tree she is in. Another one forgets the search of the one before. */
  use(work: string, ports: SearchPorts): void {
    this.ports = ports;
    if (work === this.work) return;
    this.work = work;
    this.latest += 1;
    clearTimeout(this.pause);
    this.scroll.clear();
    // Told while a screen is drawn: nothing is announced, whoever asks reads the new state.
    this.state = { ...EMPTY, recent: this.read(() => ports.recentSearches(work)) ?? [] };
  }

  /** The results the page lists, in order. */
  listed(state: SearchState = this.state): readonly SearchResult[] {
    return state.answer ? listed(state.answer.report, state.filter, state) : [];
  }

  /** The results of one list that are still on it. */
  resultsOf(key: string): readonly SearchResult[] {
    return (this.state.lists.get(key) ?? []).filter((result) => !this.state.removed.has(result.ordinal));
  }

  /** How many of one list have not been asked for yet, at most one page of them. */
  restOf(key: string, count: number): number {
    return Math.min(PAGE, count - (this.state.lists.get(key)?.length ?? 0));
  }

  /** What she writes: the search starts when she stops. */
  type(words: string): void {
    this.set({ words });
    clearTimeout(this.pause);
    if (words.trim() === '') void this.run();
    else this.pause = setTimeout(() => void this.run(), PAUSE_MS);
  }

  /** The keyboard's «Buscar»: searches at once what was not searched yet, and keeps it among the last ones. */
  async enter(words = this.state.words): Promise<void> {
    clearTimeout(this.pause);
    this.set({ words });
    if (this.state.answer?.words !== words || this.state.failed) await this.run();
    this.remember();
  }

  async run(): Promise<void> {
    clearTimeout(this.pause);
    const words = this.state.words;
    const turn = ++this.latest;
    const ports = this.ports;
    if (!ports || words.trim() === '') return this.set({ ...NOTHING, searching: false, failed: false });
    this.set({ failed: false });
    const slow = setTimeout(() => turn === this.latest && this.set({ searching: true }), SLOW_MS);
    try {
      const report = JSON.parse(await (this.stub ? this.stub(this.work, words) : ports.searchWork(this.work, words))) as SearchReport | null;
      if (report && turn === this.latest) this.take(words, report);
    } catch {
      if (turn === this.latest) this.fail();
    } finally {
      clearTimeout(slow);
      if (turn === this.latest) this.set({ searching: false });
    }
  }

  private fail(): void {
    this.set({ ...NOTHING, failed: true });
  }

  private take(words: string, report: SearchReport): void {
    this.scroll.clear();
    this.set({ ...NOTHING, lists: firstLists(report), answer: { words, report } });
  }

  filterBy(filter: SearchArea | null): void {
    this.scroll.delete('');
    this.set({ filter, inside: null });
  }

  choose(ordinal: number | null): void {
    this.set({ picked: ordinal });
  }

  /** The iPhone's sheet over the list, or none. */
  show(sheet: number | null): void {
    this.set(sheet === null ? { sheet } : { sheet, picked: sheet });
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
    if (open.delete(key)) return this.set({ open });
    this.set({ open: open.add(key) });
    if (!this.state.lists.has(key)) await this.more(area, group);
  }

  /** The iPhone's own list of one folded group. */
  async enterGroup(inside: Inside): Promise<void> {
    this.set({ inside });
    if (!this.state.lists.has(listKey(inside.area, inside.group))) await this.more(inside.area, inside.group);
  }

  leaveGroup(): void {
    this.set({ inside: null });
  }

  /** Fifty more of a place or of one of its groups. */
  async more(area: SearchArea, group: string | null): Promise<void> {
    const { answer } = this.state;
    const ports = this.ports;
    if (!answer || !ports) return;
    const key = listKey(area, group);
    const held = this.state.lists.get(key) ?? [];
    try {
      const page = JSON.parse(await ports.searchPage(this.work, answer.words, area, group ?? undefined, held.length)) as { results: SearchResult[] };
      if (this.state.answer === answer) this.set({ lists: new Map(this.state.lists).set(key, [...held, ...page.results]) });
    } catch {
      if (this.state.answer === answer) this.fail();
    }
  }

  /** Where the result she opened stands among those of the filter: from 1. */
  positionOfTrip(): { readonly words: string; readonly at: number; readonly total: number } | null {
    const { answer, filter, trip } = this.state;
    if (!answer || !trip) return null;
    const { counts } = answer.report;
    return { words: answer.words, at: positionOf(counts, filter, trip.ordinal) + 1, total: totalOf(counts, filter) };
  }

  /** The result of the filter `delta` places from the one she opened, listed and chosen; null past either end. */
  async step(delta: number): Promise<SearchResult | null> {
    const { answer, filter, trip } = this.state;
    const ports = this.ports;
    if (!answer || !trip || !ports) return null;
    const at = positionOf(answer.report.counts, filter, trip.ordinal) + delta;
    if (at < 0 || at >= totalOf(answer.report.counts, filter)) return null;
    let found: SearchResult | undefined;
    try {
      const page = JSON.parse(await ports.searchPage(this.work, answer.words, filter ?? undefined, undefined, at)) as { results: SearchResult[] };
      found = page.results[0];
    } catch {
      return null;
    }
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

  /** Asks again about a result: the same words in a new sentence take its place; otherwise it says what became of it. */
  async recheck(result: SearchResult): Promise<void> {
    const { answer } = this.state;
    const ports = this.ports;
    if (!answer || !ports) return;
    let found: SearchRecheck;
    try {
      found = JSON.parse(await ports.searchRecheck(this.work, answer.words, JSON.stringify(result))) as SearchRecheck;
    } catch {
      return;
    }
    if (this.state.answer === answer) this.judge(result.ordinal, found);
  }

  private judge(ordinal: number, found: SearchRecheck): void {
    const verdicts = new Map(this.state.verdicts);
    if (found.state !== 'same' && found.state !== 'changed') return this.set({ verdicts: verdicts.set(ordinal, verdictOf(found)) });
    const known = verdicts.delete(ordinal);
    if (found.state === 'changed') this.set({ lists: replaced(this.state.lists, { ...found.result, ordinal }), verdicts });
    else if (known) this.set({ verdicts });
  }

  /** «Abrir»: the strip stands on the result's place, and that place is opened. */
  openResult(result: SearchResult): void {
    this.travel(result);
    this.opener(result);
  }

  /** She opened a result: the strip stands on its place until she leaves the search. The one before opened again is another trip. */
  travel(trip: SearchResult): void {
    this.set({ trip: { ...trip }, picked: trip.ordinal });
    this.remember();
  }

  leave(): void {
    this.set({ trip: null });
  }

  from(origin: Origin): void {
    this.set({ origin });
  }

  private read(last: () => string): string[] | null {
    try {
      return JSON.parse(last()) as string[];
    } catch {
      // The last searches are a convenience of this device: the search goes on without them.
      return null;
    }
  }

  private kept(last: () => string): void {
    const recent = this.read(last);
    if (recent) this.set({ recent });
  }

  /** A search she made: not each letter of it. */
  remember(): void {
    const ports = this.ports;
    const words = this.state.words.trim();
    if (ports && words) this.kept(() => ports.rememberSearch(this.work, words));
  }

  forget(): void {
    try {
      this.ports?.forgetSearches(this.work);
      this.set({ recent: [] });
    } catch {
      // They stay listed: nothing was forgotten.
    }
  }

  /** A button elsewhere asks for the page with `words` written and searched. */
  ask(words: string): void {
    this.set({ filter: null });
    void this.enter(words);
  }
}
