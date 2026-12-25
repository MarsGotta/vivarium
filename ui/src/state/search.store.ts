import { DestroyRef, Injectable, computed, inject, signal } from '@angular/core';
import type { SearchArea, SearchRecheck, SearchReport, SearchResult } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import type { Place } from '../rules/history';
import { PAGE, type Verdict, firstLists, listKey, listOf, listed, positionOf, replaced, totalOf, verdictOf } from '../rules/search';
import { WorkStore } from './work.store';

/** How long after her last key a search starts, and how long it takes before «Buscando» is shown. */
const PAUSE_MS = 400;
const SLOW_MS = 200;

export type { Verdict };

/** Where the result she opened took her: the strip stands there, and nowhere else. */
export interface Trip {
  readonly result: SearchResult;
  readonly place: Place;
}

/** A search that answered: the words it looked for and what it found. */
export interface Answer {
  readonly words: string;
  readonly report: SearchReport;
}

const without = <K, V>(map: ReadonlyMap<K, V>, key: K): ReadonlyMap<K, V> => new Map([...map].filter(([held]) => held !== key));

/**
 * The search of the open work (P24). It lives with the workspace: the page comes back as she left it, and closing the tree
 * forgets it. Its last words are kept by the engine, on this computer.
 */
@Injectable()
export class SearchStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  /** The words in the field. */
  readonly words = signal('');
  readonly filter = signal<SearchArea | null>(null);
  readonly answer = signal<Answer | null>(null);
  /** A search has taken long enough to say so. */
  readonly searching = signal(false);
  readonly failed = signal(false);
  private readonly lists = signal<ReadonlyMap<string, readonly SearchResult[]>>(new Map());
  /** The folded groups that are open, by their key. */
  readonly open = signal<ReadonlySet<string>>(new Set());
  private readonly picked = signal<number | null>(null);
  private readonly removed = signal<ReadonlySet<number>>(new Set());
  readonly verdicts = signal<ReadonlyMap<number, Verdict>>(new Map());
  readonly recent = signal<readonly string[]>([]);
  /** The result she opened, while the search is on. */
  readonly trip = signal<Trip | null>(null);
  /** How far down the page she was. */
  scroll = 0;
  /** Asked to take the keyboard again, with the words selected to write over them. */
  readonly selectAsked = signal(0);
  /** A button elsewhere asked for the page, with these words written and searched. */
  readonly asked = signal<{ readonly words: string } | null>(null);
  private pause: ReturnType<typeof setTimeout> | undefined;
  private latest = 0;

  constructor() {
    inject(DestroyRef).onDestroy(() => clearTimeout(this.pause));
  }

  /** The results the page lists, in order. */
  readonly listed = computed<readonly SearchResult[]>(() => {
    const answer = this.answer();
    return answer ? listed(answer.report, this.filter(), { lists: this.lists(), open: this.open(), removed: this.removed() }) : [];
  });
  /** The result at the right: the one she chose while it is listed, else the first. */
  readonly chosen = computed<SearchResult | null>(() => {
    const rows = this.listed();
    return rows.find((result) => result.ordinal === this.picked()) ?? rows[0] ?? null;
  });

  /** The results of one list that are still on it. */
  resultsOf(key: string): readonly SearchResult[] {
    const gone = this.removed();
    return (this.lists().get(key) ?? []).filter((result) => !gone.has(result.ordinal));
  }

  /** How many of one list have not been asked for yet, at most one page of them. */
  restOf(key: string, count: number): number {
    return Math.min(PAGE, count - (this.lists().get(key)?.length ?? 0));
  }

  /** What she writes: the search starts when she stops. */
  type(words: string): void {
    this.words.set(words);
    clearTimeout(this.pause);
    if (words.trim() === '') void this.run();
    else this.pause = setTimeout(() => void this.run(), PAUSE_MS);
  }

  /** ↵: searches at once what was not searched yet, and keeps it among the last ones. */
  async enter(): Promise<void> {
    clearTimeout(this.pause);
    const words = this.words();
    if (this.answer()?.words !== words || this.failed()) await this.run();
    await this.remember(words);
  }

  async run(): Promise<void> {
    clearTimeout(this.pause);
    const words = this.words();
    const turn = ++this.latest;
    const work = this.work.work()?.id;
    this.failed.set(false);
    if (!work || words.trim() === '') return this.clear();
    const slow = setTimeout(() => turn === this.latest && this.searching.set(true), SLOW_MS);
    try {
      if (!await this.work.flushPending()) return;
      const report = await this.engine.searchWork(work, words);
      if (report && turn === this.latest) this.take(words, report);
    } catch {
      if (turn === this.latest) this.fail();
    } finally {
      clearTimeout(slow);
      if (turn === this.latest) this.searching.set(false);
    }
  }

  private clear(): void {
    this.searching.set(false);
    this.answer.set(null);
    this.lists.set(new Map());
    this.picked.set(null);
    this.trip.set(null);
  }

  private fail(): void {
    this.clear();
    this.failed.set(true);
  }

  private take(words: string, report: SearchReport): void {
    this.lists.set(firstLists(report));
    this.open.set(new Set());
    this.removed.set(new Set());
    this.verdicts.set(new Map());
    this.picked.set(null);
    this.trip.set(null);
    this.scroll = 0;
    this.answer.set({ words, report });
  }

  choose(ordinal: number): void {
    this.picked.set(ordinal);
  }

  remove(ordinal: number): void {
    const rows = this.listed();
    const at = rows.findIndex((result) => result.ordinal === ordinal);
    this.removed.update((gone) => new Set([...gone, ordinal]));
    this.picked.set((rows[at + 1] ?? rows[at - 1])?.ordinal ?? null);
  }

  /** Opens or folds a group; the first time it opens, its first results come. */
  async toggle(area: SearchArea, group: string): Promise<void> {
    const key = listKey(area, group);
    if (this.open().has(key)) {
      this.open.update((open) => new Set([...open].filter((held) => held !== key)));
      return;
    }
    this.open.update((open) => new Set([...open, key]));
    if (!this.lists().has(key)) await this.more(area, group);
  }

  /** Fifty more of a place or of one of its groups. */
  async more(area: SearchArea, group: string | null): Promise<void> {
    const answer = this.answer();
    const work = this.work.work()?.id;
    if (!answer || !work) return;
    const key = listKey(area, group);
    const held = this.lists().get(key) ?? [];
    try {
      const page = await this.engine.searchPage(work, answer.words, { area, group, offset: held.length });
      if (this.answer() === answer) this.lists.update((lists) => new Map(lists).set(key, [...held, ...page.results]));
    } catch {
      if (this.answer() === answer) this.fail();
    }
  }

  /** The result of the filter `delta` places from the one at `ordinal`, listed and chosen; null past either end. */
  async step(ordinal: number, delta: number): Promise<SearchResult | null> {
    const answer = this.answer();
    const work = this.work.work()?.id;
    if (!answer || !work) return null;
    const area = this.filter();
    const at = positionOf(answer.report.counts, area, ordinal) + delta;
    if (at < 0 || at >= totalOf(answer.report.counts, area)) return null;
    const page = await this.engine.searchPage(work, answer.words, { area, group: null, offset: at });
    const found = page.results[0];
    if (!found || this.answer() !== answer) return null;
    await this.bringIn(found);
    this.choose(found.ordinal);
    return found;
  }

  /** Has `result` in its list, opening the group it folds under. */
  private async bringIn(result: SearchResult): Promise<void> {
    const answer = this.answer();
    if (!answer) return;
    const { area, group, count } = listOf(answer.report, result);
    const key = listKey(area, group);
    if (group !== null) this.open.update((open) => new Set([...open, key]));
    const has = (): boolean => (this.lists().get(key) ?? []).some((one) => one.ordinal === result.ordinal);
    while (!has() && this.restOf(key, count) > 0 && !this.failed()) await this.more(area, group);
  }

  /** Asks again about a result: the same words in a new sentence take its place; otherwise it says what became of it. */
  async recheck(result: SearchResult): Promise<SearchResult | null> {
    const answer = this.answer();
    const work = this.work.work()?.id;
    if (!answer || !work) return null;
    let found: SearchRecheck;
    try {
      found = await this.engine.searchRecheck(work, answer.words, result);
    } catch {
      return result;
    }
    if (this.answer() !== answer) return null;
    return this.judge(result.ordinal, found);
  }

  private judge(ordinal: number, found: SearchRecheck): SearchResult | null {
    if (found.state === 'same' || found.state === 'changed') {
      const next = { ...found.result, ordinal };
      this.lists.update((lists) => replaced(lists, next));
      this.verdicts.update((verdicts) => without(verdicts, ordinal));
      return next;
    }
    this.verdicts.update((verdicts) => new Map(verdicts).set(ordinal, verdictOf(found)));
    return null;
  }

  async loadRecent(): Promise<void> {
    const work = this.work.work()?.id;
    if (work) this.recent.set(await this.engine.recentSearches(work).catch(() => []));
  }

  /** A search she made: not each letter of it. */
  async remember(asked = this.words()): Promise<void> {
    const work = this.work.work()?.id;
    const words = asked.trim();
    if (!work || !words) return;
    this.recent.set(await this.engine.rememberSearch(work, words).catch(() => this.recent()));
  }

  async forget(): Promise<void> {
    const work = this.work.work()?.id;
    if (!work) return;
    await this.engine.forgetSearches(work).then(() => this.recent.set([]), () => undefined);
  }

  /** Opens the page with `words` written and searched. */
  ask(words: string): void {
    this.asked.set({ words });
  }
}
