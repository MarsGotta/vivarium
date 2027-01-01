// Plain TypeScript, no framework: what the page «Buscar en toda la obra» works out from the engine's answer (P24).
import type { SearchArea, SearchCounts, SearchPlace, SearchRange, SearchRecheck, SearchReport, SearchResult } from '../../engine/bindings';

/** The places of a search, in the order they are shown. */
export const AREAS: readonly SearchArea[] = ['branches', 'roots', 'tree', 'notebook', 'material', 'conversations'];

/** How many results come at a time, as the engine hands them out. */
export const PAGE = 50;

/** How many there are under a filter; all of them with none. */
export function totalOf(counts: SearchCounts, filter: SearchArea | null): number {
  return filter === null ? counts.total : counts[filter];
}

/** Where a result stands among those of the filter, from 0: the places before its own are not in a filter of one place. */
export function positionOf(counts: SearchCounts, filter: SearchArea | null, ordinal: number): number {
  if (filter === null) return ordinal;
  const before = AREAS.slice(0, AREAS.indexOf(filter)).reduce((sum, area) => sum + counts[area], 0);
  return ordinal - before;
}

/** The chips over the results: «Todo» and each place that has some, and the chosen one even when it has none. */
export function filtersOf(counts: SearchCounts, filter: SearchArea | null): readonly { readonly filter: SearchArea | null; readonly count: number }[] {
  const places = AREAS.filter((area) => counts[area] > 0 || filter === area).map((area) => ({ filter: area, count: counts[area] }));
  return [{ filter: null, count: counts.total }, ...places];
}

/** The key a list of results is kept by: a place, or one of its folded groups. */
export function listKey(area: SearchArea, group: string | null): string {
  return group === null ? area : `${area}/${group}`;
}

/** The group a result folds under, when its place folds. */
export function groupOf(place: SearchPlace): string | null {
  if (place.area === 'branches') return place.groupId;
  return place.area === 'roots' ? place.typeId : null;
}

/** What a result that no longer reads the same says; one that does says nothing. */
export type Verdict = 'changed' | 'gone' | 'unread';

export function verdictOf(found: Extract<SearchRecheck, { state: 'noLongerSays' | 'gone' | 'unread' }>): Verdict {
  return found.state === 'noLongerSays' ? 'changed' : found.state;
}

/** The first results of each place that does not fold, by list, as the answer brings them. */
export function firstLists(report: SearchReport): ReadonlyMap<string, readonly SearchResult[]> {
  return new Map(report.areas.filter((area) => !area.groups.length).map((area) => [listKey(area.area, null), area.results]));
}

/** The list a result is in, and how many that list holds. */
export function listOf(report: SearchReport, result: SearchResult): { readonly area: SearchArea; readonly group: string | null; readonly count: number } {
  const area = result.place.area;
  const found = report.areas.find((one) => one.area === area);
  const group = found?.groups.length ? groupOf(result.place) : null;
  const counted = group === null ? found : found?.groups.find((one) => one.id === group);
  return { area, group, count: counted?.count ?? 0 };
}

/** The lists with `next` in the place of the result that had its number. */
export function replaced(lists: ReadonlyMap<string, readonly SearchResult[]>, next: SearchResult): ReadonlyMap<string, readonly SearchResult[]> {
  const put = (rows: readonly SearchResult[]): readonly SearchResult[] => rows.map((row) => (row.ordinal === next.ordinal ? next : row));
  return new Map([...lists].map(([key, rows]) => [key, put(rows)]));
}

/** A piece of a sentence: a match, or what is between two. */
export interface Piece {
  readonly text: string;
  readonly hit: boolean;
}

export function piecesOf(text: string, matches: readonly SearchRange[]): readonly Piece[] {
  const pieces: Piece[] = [];
  let at = 0;
  for (const { start, end } of matches) {
    if (start > at) pieces.push({ text: text.slice(at, start), hit: false });
    pieces.push({ text: text.slice(start, end), hit: true });
    at = end;
  }
  if (at < text.length) pieces.push({ text: text.slice(at), hit: false });
  return pieces;
}

/** What the page holds of a search: the results that came, by list; the groups that are open; the results taken off. */
export interface Held {
  readonly lists: ReadonlyMap<string, readonly SearchResult[]>;
  readonly open: ReadonlySet<string>;
  readonly removed: ReadonlySet<number>;
}

/** The results in the order the screen lists them: those of the filter, open lists only, without the ones taken off. */
export function listed(report: SearchReport, filter: SearchArea | null, held: Held): readonly SearchResult[] {
  return report.areas
    .filter((area) => filter === null || area.area === filter)
    .flatMap((area) => {
      const keys = area.groups.length ? area.groups.map((group) => listKey(area.area, group.id)).filter((key) => held.open.has(key)) : [listKey(area.area, null)];
      return keys.flatMap((key) => held.lists.get(key) ?? []);
    })
    .filter((result) => !held.removed.has(result.ordinal));
}

function sharedEnd(one: string, other: string): number {
  let length = 0;
  while (length < one.length && length < other.length && one[one.length - 1 - length] === other[other.length - 1 - length]) length += 1;
  return length;
}

function sharedStart(one: string, other: string): number {
  let length = 0;
  while (length < one.length && length < other.length && one[length] === other[length]) length += 1;
  return length;
}

/** Where `word` stands in `text` with the most of its sentence around it; -1 when `text` does not say it. */
function nearest(text: string, word: string, before: string, after: string): number {
  let best = -1;
  let score = -1;
  for (let at = text.indexOf(word); at >= 0 && word !== ''; at = text.indexOf(word, at + 1)) {
    const near = sharedEnd(text.slice(0, at), before) + sharedStart(text.slice(at + word.length), after);
    if (near > score) [best, score] = [at, near];
  }
  return best;
}

/**
 * Where the matches of a sentence stand in a longer text that shows it, whole or cut in pieces: each match is taken where the
 * most of the sentence stands around it. Empty when none is there.
 */
export function placedMatches(text: string, sentence: string, matches: readonly SearchRange[]): readonly SearchRange[] {
  return matches.flatMap(({ start, end }) => {
    const at = nearest(text, sentence.slice(start, end), sentence.slice(0, start), sentence.slice(end));
    return at < 0 ? [] : [{ start: at, end: at + end - start }];
  });
}
