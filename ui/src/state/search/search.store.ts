import { DestroyRef, Injectable, computed, inject, signal } from '@angular/core';
import type { SearchArea, SearchResult } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import type { Place } from '../../rules/shell/history';
import type { Verdict } from '../../rules/search/search';
import { type Answer, NO_SEARCH, SearchSession, type SearchPorts, type SearchState } from '../../rules/search/search-session';
import { EditorSessionStore } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

export type { Answer, Verdict };

/** Where the result she opened took her: the strip stands there, and nowhere else. */
export interface Trip {
  readonly result: SearchResult;
  readonly place: Place;
}

/**
 * The search of the open work (P24). It lives with the workspace: the page comes back as she left it, and closing the tree
 * forgets it. Its last words are kept by the engine, on this computer.
 */
@Injectable()
export class SearchStore {
  private readonly engine = inject(Engine);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly search = new SearchSession(NO_SEARCH, () => this.ports());
  /** What the page holds, as the rules of both apps keep it. */
  private readonly state = signal<SearchState>(NO_SEARCH);
  /** The words in the field. */
  readonly words = computed(() => this.state().words);
  readonly filter = computed(() => this.state().filter);
  readonly answer = computed(() => this.state().answer);
  /** A search has taken long enough to say so. */
  readonly searching = computed(() => this.state().searching);
  readonly failed = computed(() => this.state().failed);
  /** The folded groups that are open, by their key. */
  readonly open = computed(() => this.state().open);
  readonly verdicts = computed(() => this.state().verdicts);
  readonly recent = signal<readonly string[]>([]);
  /** The result she opened, while the search is on. */
  private readonly taken = signal<Trip | null>(null);
  readonly trip = this.taken.asReadonly();
  /** How far down the page she was. */
  scroll = 0;
  private readonly selections = signal(0);
  /** Asked to take the keyboard again, with the words selected to write over them. */
  readonly selectAsked = this.selections.asReadonly();
  /** A button elsewhere asked for the page, with these words written and searched. */
  private readonly wanted = signal<{ readonly words: string } | null>(null);
  readonly asked = this.wanted.asReadonly();

  constructor() {
    this.search.subscribe(() => this.state.set(this.search.get()));
    this.search.onDrop = () => {
      this.taken.set(null);
      this.scroll = 0;
    };
    inject(DestroyRef).onDestroy(() => this.search.stop());
  }

  /** The strip stands on the result she opened; none ends the trip. */
  stand(trip: Trip | null): void {
    this.taken.set(trip);
  }

  askToSelect(): void {
    this.selections.update((times) => times + 1);
  }

  /** The words a button asked for have been written. */
  answered(): void {
    this.wanted.set(null);
  }

  private ports(): SearchPorts | null {
    const work = this.openWork.id();
    if (!work) return null;
    return {
      ready: () => this.session.flushPending(),
      search: (words) => this.engine.searchWork(work, words),
      page: (words, ask) => this.engine.searchPage(work, words, ask),
      recheck: (words, result) => this.engine.searchRecheck(work, words, result),
    };
  }

  /** The results the page lists, in order. */
  readonly listed = computed(() => this.search.listed(this.state()));
  /** The result at the right: the one she chose while it is listed, else the first. */
  readonly chosen = computed<SearchResult | null>(() => {
    const rows = this.listed();
    const picked = this.state().picked;
    return rows.find((result) => result.ordinal === picked) ?? rows[0] ?? null;
  });

  /** The results of one list that are still on it. */
  resultsOf(key: string): readonly SearchResult[] {
    return this.search.resultsOf(key, this.state());
  }

  /** How many of one list have not been asked for yet, at most one page of them. */
  restOf(key: string, count: number): number {
    return this.search.restOf(key, count, this.state());
  }

  write(words: string): void {
    this.search.write(words);
  }

  /** What she writes: the search starts when she stops. */
  type(words: string): void {
    this.search.type(words);
  }

  /** ↵: searches at once what was not searched yet, and keeps it among the last ones; `words` when she pressed them elsewhere. */
  async enter(words = this.words()): Promise<void> {
    await this.search.enter(words);
    await this.remember(words);
  }

  run(): Promise<void> {
    return this.search.run();
  }

  filterBy(filter: SearchArea | null): void {
    this.search.filterBy(filter);
  }

  choose(ordinal: number): void {
    this.search.choose(ordinal);
  }

  remove(ordinal: number): void {
    this.search.remove(ordinal);
  }

  toggle(area: SearchArea, group: string): Promise<void> {
    return this.search.toggle(area, group);
  }

  more(area: SearchArea, group: string | null): Promise<void> {
    return this.search.more(area, group);
  }

  step(ordinal: number, delta: number): Promise<SearchResult | null> {
    return this.search.stepFrom(ordinal, delta);
  }

  recheck(result: SearchResult): Promise<SearchResult | null> {
    return this.search.recheck(result);
  }

  async loadRecent(): Promise<void> {
    const work = this.openWork.id();
    if (work) this.recent.set(await this.engine.recentSearches(work).catch(() => []));
  }

  /** A search she made: not each letter of it. */
  async remember(asked = this.words()): Promise<void> {
    const work = this.openWork.id();
    const words = asked.trim();
    if (!work || !words) return;
    this.recent.set(await this.engine.rememberSearch(work, words).catch(() => this.recent()));
  }

  async forget(): Promise<void> {
    const work = this.openWork.id();
    if (!work) return;
    await this.engine.forgetSearches(work).then(() => this.recent.set([]), () => undefined);
  }

  /** Opens the page with `words` written and searched. */
  ask(words: string): void {
    this.wanted.set({ words });
  }
}
