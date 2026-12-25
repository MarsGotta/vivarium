/** What a thing on a view says when the author points at it (ComoSeUsa): its name, what it is about, and the figure in words. */
export interface TipText {
  readonly title: string;
  readonly body?: string | null;
  readonly foot?: string | null;
}

interface Box {
  readonly left: number;
  readonly top: number;
  readonly right: number;
  readonly bottom: number;
}

interface Size {
  readonly width: number;
  readonly height: number;
}

/** The air between the card, what it explains and the edges of the window. */
const GAP = 8;

/** Where the card goes: centred under what it explains, over it when there is no room below, and always inside the window. */
export function tipPlace(target: Box, card: Size, frame: Size): { left: number; top: number } {
  const centred = (target.left + target.right - card.width) / 2;
  const left = Math.max(GAP, Math.min(centred, frame.width - card.width - GAP));
  const below = target.bottom + GAP;
  const top = below + card.height + GAP <= frame.height ? below : Math.max(GAP, target.top - GAP - card.height);
  return { left: Math.round(left), top: Math.round(top) };
}
