// Plain TypeScript, no framework: where the bar over a selection stands, in points of the window.

/** The selection on the screen: where it begins, where it ends, and the top of the text's own area. */
export interface SelectionPlace {
  readonly top: number;
  readonly left: number;
  readonly bottom: number;
  readonly floor: number;
}

export interface Size {
  readonly width: number;
  readonly height: number;
}

/** The air the bar keeps to the edges of the window. */
const EDGE = 8;

/** Over the start of the selection, whole and at its own width whatever stands beside the text; under its end when there is no
 *  room above, and at the top of the text when the selection fills it. It only moves aside at the edge of the window. */
export function barPlace(selection: SelectionPlace, bar: Size, screen: Size): { readonly top: number; readonly left: number } {
  const above = selection.top - bar.height;
  const below = selection.bottom + EDGE;
  const fitsBelow = below + bar.height + EDGE <= screen.height;
  const top = above >= selection.floor ? above : fitsBelow ? below : selection.floor + EDGE;
  return { top: Math.round(top), left: Math.round(Math.max(EDGE, Math.min(selection.left, screen.width - bar.width - EDGE))) };
}
