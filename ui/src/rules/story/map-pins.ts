// The nodes of a map the author put in place, and what comes back when the engine could not keep what she did.

/** Where the middle of a node stands, in the graph's own pixels. */
export interface Point {
  readonly x: number;
  readonly y: number;
}

/** The pins of a map, by root. */
export type Pins = ReadonlyMap<string, Point>;

/**
 * After a node that could not be kept where it was put (`placed`): it alone goes back to where it stood `before`. What she
 * did to the map meanwhile stays, this node included when she has moved it again.
 */
export function putBack(now: Pins, before: Pins, root: string, placed: Point): Pins {
  if (now.get(root) !== placed) return now;
  const pins = new Map(now);
  const was = before.get(root);
  if (was) pins.set(root, was);
  else pins.delete(root);
  return pins;
}

/** After a «Reordenar» that could not be kept: the pins there were come back, and a node put down since stays where it is. */
export function broughtBack(now: Pins, before: Pins): Pins {
  return new Map([...before, ...now]);
}
