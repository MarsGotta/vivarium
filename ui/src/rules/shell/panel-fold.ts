// The panel folds by itself where there is no room for it beside the text, and comes back when there is, unless the author has
// said since what she wants. Plain TypeScript.

/** Why the panel folds by itself: a window under 1200 points, or a document in the editor. */
export type FoldReason = 'window' | 'document';

export interface PanelFold {
  readonly shown: boolean;
  /** Everything that holds it folded by itself: it comes back once none does. */
  readonly holding: readonly FoldReason[];
}

export const UNFOLDED: PanelFold = { shown: true, holding: [] };

/** The author, or something she asked for, shows the panel or hides it: from here on that is how she wants it. */
export function setByHand(shown: boolean): PanelFold {
  return { shown, holding: [] };
}

/** `reason` starts to hold, or stops holding. One she had folded is hers, and nothing brings it back. */
export function folding(fold: PanelFold, reason: FoldReason, holds: boolean): PanelFold {
  const others = fold.holding.filter((other) => other !== reason);
  if (holds) return fold.shown || fold.holding.length > 0 ? { shown: false, holding: [...others, reason] } : fold;
  return others.length === fold.holding.length ? fold : { shown: others.length === 0, holding: others };
}
