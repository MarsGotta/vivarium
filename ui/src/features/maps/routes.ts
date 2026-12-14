// Plain TypeScript, no framework: how the map's lines go from one root to another without running through the roots in
// between. A line is straight when nothing stands in its way; otherwise it bends, a little and then more, to the side
// that leaves every other chip and every «sabe» note clear.

/** A box on the map, by its centre and its size, in the graph's pixels. */
export interface Box {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

/** Where a line runs: its path for the SVG and the point its words sit on. */
export interface Route {
  readonly d: string;
  readonly x: number;
  readonly y: number;
}

/** How far a line keeps from a box it passes. */
const CLEAR = 6;
/** How far the bend is tried, to one side and then the other: never so far that a line sweeps across the map. */
const BENDS = [30, -30, 60, -60, 90, -90, 120, -120];
const SAMPLES = 24;

interface Point {
  readonly x: number;
  readonly y: number;
}

function inside(point: Point, box: Box): boolean {
  return Math.abs(point.x - box.x) * 2 < box.w + 2 * CLEAR && Math.abs(point.y - box.y) * 2 < box.h + 2 * CLEAR;
}

/** The point at `t` of the curve from `a` to `b` that bends toward `c` (a straight line when `c` is the middle). */
function at(a: Point, c: Point, b: Point, t: number): Point {
  const u = 1 - t;
  return { x: u * u * a.x + 2 * u * t * c.x + t * t * b.x, y: u * u * a.y + 2 * u * t * c.y + t * t * b.y };
}

/** How many sampled points of the curve fall on a box in the way. */
function hits(a: Point, c: Point, b: Point, boxes: readonly Box[]): number {
  let count = 0;
  for (let step = 1; step < SAMPLES; step += 1) {
    const point = at(a, c, b, step / SAMPLES);
    if (boxes.some((box) => inside(point, box))) count += 1;
  }
  return count;
}

/** The bend that leaves every box clear, the smallest first; when none does, the one that touches the fewest. */
function bend(a: Point, b: Point, boxes: readonly Box[]): Point {
  const middle = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
  const length = Math.hypot(b.x - a.x, b.y - a.y) || 1;
  const across = { x: -(b.y - a.y) / length, y: (b.x - a.x) / length };
  let best = { control: middle, count: hits(a, middle, b, boxes) };
  for (const offset of BENDS) {
    if (best.count === 0) break;
    const control = { x: middle.x + across.x * offset * 2, y: middle.y + across.y * offset * 2 };
    const count = hits(a, control, b, boxes);
    if (count < best.count) best = { control, count };
  }
  return best.control;
}

/**
 * The route of a line from `a` to `b`: `own` are the boxes of its two ends (the line starts and ends under them), `others`
 * every box it must keep clear, the «sabe» notes of its own ends included.
 */
export function route(a: Point, b: Point, others: readonly Box[]): Route {
  const near = others.filter((box) => box.x + box.w / 2 + CLEAR > Math.min(a.x, b.x) - 260 && box.x - box.w / 2 - CLEAR < Math.max(a.x, b.x) + 260
    && box.y + box.h / 2 + CLEAR > Math.min(a.y, b.y) - 260 && box.y - box.h / 2 - CLEAR < Math.max(a.y, b.y) + 260);
  const c = bend(a, b, near);
  const middle = at(a, c, b, 0.5);
  const round = (value: number): number => Math.round(value * 10) / 10;
  return { d: `M ${round(a.x)} ${round(a.y)} Q ${round(c.x)} ${round(c.y)} ${round(b.x)} ${round(b.y)}`, x: round(middle.x), y: round(middle.y) };
}
