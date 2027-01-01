// Plain TypeScript, no framework: the places the author has been in an open work, so that «Atrás» can walk back through them.

/** A view of the work that stands in place of the writing row. */
export type ViewName = 'map' | 'timeline' | 'canon' | 'knowledge' | 'calendar' | 'metrics-roots' | 'metrics-craft' | 'chat' | 'search' | 'tree-settings';

/** A root's canon lines, or one of the canon's documents, at a line of it when it has one. */
export type CanonLines = { readonly root: string; readonly name: string } | { readonly document: string; readonly line?: string | null };

/**
 * A view of the work, and what it is asked to show as she goes to it: a root for the map to stand around, the lines the canon
 * is to open at. The view takes what it is asked once, so going back does not ask it again.
 */
export type ViewPlace =
  | { readonly kind: 'view'; readonly view: 'map'; readonly root?: string }
  | { readonly kind: 'view'; readonly view: 'canon'; readonly lines?: CanonLines }
  | { readonly kind: 'view'; readonly view: Exclude<ViewName, 'map' | 'canon'> };

/** One screen of the work: a view, a branch in the editor, a root's page or the notebook. */
export type Place =
  | ViewPlace
  | { readonly kind: 'branch'; readonly id: string }
  | { readonly kind: 'root'; readonly id: string }
  | { readonly kind: 'notebook'; readonly section: string | null }
  | { readonly kind: 'templates'; readonly id: string | null };

/** The most places kept: the oldest go first. */
export const REMEMBERED = 40;

export function samePlace(a: Place | null, b: Place | null): boolean {
  if (a === null || b === null) return a === b;
  if (a.kind !== b.kind) return false;
  if (a.kind === 'view' && b.kind === 'view') return a.view === b.view;
  if (a.kind === 'notebook' && b.kind === 'notebook') return a.section === b.section;
  return 'id' in a && 'id' in b && a.id === b.id;
}

/** The places after the author leaves `place`: it is kept unless it is the one on top already. */
export function remember(stack: readonly Place[], place: Place): readonly Place[] {
  if (samePlace(stack.at(-1) ?? null, place)) return stack;
  return [...stack, place].slice(-REMEMBERED);
}

/** The place «Atrás» goes to from `current`, and what stays: places the author is already in are passed over. */
export function walkBack(stack: readonly Place[], current: Place | null): { readonly target: Place | null; readonly rest: readonly Place[] } {
  let rest = stack;
  while (rest.length > 0) {
    const target = rest.at(-1) ?? null;
    rest = rest.slice(0, -1);
    if (target && !samePlace(target, current)) return { target, rest };
  }
  return { target: null, rest };
}
