// The search of the open work (P24) on this device: the one both apps hold (`ui/src/rules/search/search-session.ts`), with what only a
// touch screen has and the bridge's JSON. It lives beside the screens, so the page comes back as she left it.
import type { SearchArea, SearchRecheck, SearchReport, SearchResult } from '@engine/bindings';

import { listKey, positionOf, totalOf } from '@ui/rules/search/search';
import { NO_SEARCH, SearchSession as Session, type SearchPorts as Asks, type SearchState as Found } from '@ui/rules/search/search-session';

/** What the bridge does for the search, as JSON text: the methods of `Space`. */
export interface SearchPorts {
  searchWork(workId: string, text: string): Promise<string>;
  searchPage(workId: string, text: string, area: string | undefined, group: string | undefined, offset: number): Promise<string>;
  searchRecheck(workId: string, text: string, result: string): Promise<string>;
  recentSearches(workId: string): string;
  rememberSearch(workId: string, text: string): string;
  forgetSearches(workId: string): void;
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

export interface SearchState extends Found {
  readonly recent: readonly string[];
  /** The result she opened, while the search is on: the strip stands on its place. */
  readonly trip: SearchResult | null;
  readonly inside: Inside | null;
  /** The result whose sheet is out on the iPhone. */
  readonly sheet: number | null;
  readonly origin: Origin | null;
}

/** What of the phone's own goes with the answer. */
const GONE = { trip: null, inside: null, sheet: null } as const;
const EMPTY: SearchState = { ...NO_SEARCH, ...GONE, recent: [], origin: null };

/** The bridge's answers, read from their JSON. */
function asks(work: string, ports: SearchPorts, search: (workId: string, text: string) => Promise<string>): Asks {
  return {
    search: async (words) => JSON.parse(await search(work, words)) as SearchReport | null,
    page: async (words, { area, group, offset }) => JSON.parse(await ports.searchPage(work, words, area ?? undefined, group ?? undefined, offset)) as { results: SearchResult[] },
    recheck: async (words, result) => JSON.parse(await ports.searchRecheck(work, words, JSON.stringify(result))) as SearchRecheck,
  };
}

export class SearchSession extends Session<SearchState> {
  private held: SearchPorts | null = null;
  private work = '';
  /** Opens the screen a result is read in, set by whoever knows the tree. */
  opener: (result: SearchResult) => void = () => undefined;
  /** How far down each list she was: the page (`''`) and the list of each place opened on its own. */
  readonly scroll = new Map<string, number>();
  /** For the screenshot build alone (`src/e2e/search.ts`): the next searches never answer, or fail. */
  stub: ((workId: string, text: string) => Promise<string>) | null = null;

  constructor() {
    super(EMPTY, () => this.held && asks(this.work, this.held, this.stub ?? this.held.searchWork.bind(this.held)), GONE);
    this.onDrop = () => this.scroll.clear();
  }

  /** The tree she is in. Another one forgets the search of the one before. */
  use(work: string, ports: SearchPorts): void {
    this.held = ports;
    if (work === this.work) return;
    this.work = work;
    this.scroll.clear();
    this.restart({ ...EMPTY, recent: this.read(() => ports.recentSearches(work)) ?? [] });
  }

  /** The keyboard's «Buscar»: searches at once what was not searched yet, and keeps it among the last ones. */
  override async enter(words = this.state.words): Promise<void> {
    await super.enter(words);
    this.remember();
  }

  override filterBy(filter: SearchArea | null): void {
    this.scroll.delete('');
    this.set({ filter, inside: null });
  }

  /** The iPhone's sheet over the list, or none. */
  show(sheet: number | null): void {
    this.set(sheet === null ? { sheet } : { sheet, picked: sheet });
  }

  /** The iPhone's own list of one folded group. */
  async enterGroup(inside: Inside): Promise<void> {
    this.set({ inside });
    if (!this.state.lists.has(listKey(inside.area, inside.group))) await this.more(inside.area, inside.group);
  }

  leaveGroup(): void {
    this.set({ inside: null });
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
    const { trip } = this.state;
    return trip ? this.stepFrom(trip.ordinal, delta) : null;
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
    const ports = this.held;
    const words = this.state.words.trim();
    if (ports && words) this.kept(() => ports.rememberSearch(this.work, words));
  }

  forget(): void {
    try {
      this.held?.forgetSearches(this.work);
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
