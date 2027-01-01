// What LibreCrono draws from the moments each root says (`seasons.ts`): the kinds to filter by, what opens or closes in a
// month and the order of reading. Plain TypeScript; the month comes in as a value.
import type { FirstMention, RootType } from '../../engine/bindings';
import type { Season, SeasonRow, Seasons } from '../story/seasons';

export interface Kind {
  readonly id: string;
  readonly one: string;
  readonly many: string;
  readonly icon: string;
}

export interface Undated {
  readonly kind: Kind;
  readonly roots: Seasons['undated'];
}

export interface Turn {
  readonly id: string;
  readonly name: string;
  readonly property: string;
  readonly turn: 'first' | 'last' | 'only';
}

/** A kind the catalogue no longer lists keeps its id as its name. */
export function kindOf(id: string, types: readonly RootType[]): Kind {
  const found = types.find((type) => type.id === id);
  return { id, one: found?.label ?? id, many: found?.plural ?? id, icon: found?.icon ?? '' };
}

/** The kinds that have dates in this work, in the catalogue's order. */
export function datedKinds(rows: readonly SeasonRow[], types: readonly RootType[]): readonly Kind[] {
  const found = [...new Set(rows.map((row) => row.kind))];
  const at = (id: string): number => types.findIndex((type) => type.id === id);
  return found.sort((a, b) => at(a) - at(b)).map((id) => kindOf(id, types));
}

export function undatedByKind(undated: Seasons['undated'], types: readonly RootType[]): readonly Undated[] {
  return [...new Set(undated.map((root) => root.kind))]
    .map((id) => ({ kind: kindOf(id, types), roots: undated.filter((root) => root.kind === id) }));
}

/** Whether any of a root's dates says a month, of any year or of one. */
export function saysMonth(row: SeasonRow): boolean {
  return row.seasons.some((season) => season.from !== null || Boolean(season.dated && (season.dated.from.month ?? season.dated.to.month)));
}

function turnOf(season: Season, month: number): Turn['turn'] | null {
  const opens = season.from === month;
  const closes = season.to === month;
  if (opens && closes) return 'only';
  return opens ? 'first' : closes ? 'last' : null;
}

/** What a month opens or closes. */
export function turnsIn(rows: readonly SeasonRow[], month: number): readonly Turn[] {
  return rows.flatMap((row) => row.seasons.flatMap((season) => {
    const turn = turnOf(season, month);
    return turn ? [{ id: row.id, name: row.name, property: season.property, turn }] : [];
  }));
}

/** The rows by where each root is first named; those no text names stay at the end, as they were. */
export function byFirstNamed(rows: readonly SeasonRow[], places: ReadonlyMap<string, number>): readonly SeasonRow[] {
  const at = (row: SeasonRow): number => places.get(row.id) ?? Number.MAX_SAFE_INTEGER;
  return [...rows].sort((a, b) => at(a) - at(b));
}

/** Where a text first names something: its place in the tree, then the paragraph. */
export function firstPlace(rows: readonly { readonly branchId: string; readonly paragraph: number }[], tree: readonly string[]): number | null {
  const places = rows.flatMap((row) => {
    const branch = tree.indexOf(row.branchId);
    return branch < 0 ? [] : [branch * 1_000_000 + row.paragraph];
  });
  return places.length ? Math.min(...places) : null;
}

/** The place in the tree where each root is first named. */
export function placesOf(found: readonly FirstMention[], tree: readonly string[]): ReadonlyMap<string, number> {
  return new Map(found.flatMap((one) => {
    const place = firstPlace([one], tree);
    return place === null ? [] : [[one.rootId, place] as const];
  }));
}
