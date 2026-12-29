import type { DiscoveryChange, Stands } from '../../engine/bindings';
import type { Glance, Row } from '../../rules/discoveries';

export { type Selection, about, ofRow, opening } from '../../rules/discoveries-act';

/** What she does on a row, a circle or a thing to look at. */
export type Act =
  | { readonly kind: 'open' | 'root' | 'remove' | 'sentence'; readonly row: Row }
  | { readonly kind: 'place'; readonly row: Row; readonly part: number }
  | { readonly kind: 'ask'; readonly row: Row; readonly parts: readonly number[]; readonly x: number; readonly y: number }
  | { readonly kind: 'answer' | 'choose' | 'yes' | 'go'; readonly glance: Glance };

/** One change to a root, and what the notice says once it is saved. */
export interface Save {
  readonly secret: string;
  readonly change: DiscoveryChange;
  readonly said: string;
}

export interface Placed {
  readonly secret: string;
  readonly who: string;
  readonly know: Stands;
  /** The position of the part, or none. */
  readonly part: number | null;
}

/** A mark dropped on a column of the same line: which, and where. */
export interface Dropped {
  readonly secret: string;
  readonly who: string;
  readonly column: number;
  readonly x: number;
  readonly y: number;
}

/** Where to open or go from the panel. */
export type Go =
  | { readonly root: string }
  | { readonly part: number }
  | { readonly ai: string }
  | { readonly open: string }
  | { readonly unpointed: true }
  | { readonly fine: { readonly key: string; readonly fact: string } };

/** A moment just placed in a part already written, whose sentence has yet to be pointed at. */
export interface Written {
  readonly secret: string;
  readonly part: string;
}
