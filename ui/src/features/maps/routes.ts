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

/** The bend that leaves every box clear, the smallest first; when none does, the one that touches the fewest, and how many it touches. */
export function bendOf(a: Point, b: Point, boxes: readonly Box[], tries = BENDS.length): { readonly control: Point; readonly count: number } {
  const middle = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 };
  const length = Math.hypot(b.x - a.x, b.y - a.y) || 1;
  const across = { x: -(b.y - a.y) / length, y: (b.x - a.x) / length };
  let best = { control: middle, count: hits(a, middle, b, boxes) };
  for (const offset of BENDS.slice(0, tries)) {
    if (best.count === 0) break;
    const control = { x: middle.x + across.x * offset * 2, y: middle.y + across.y * offset * 2 };
    const count = hits(a, control, b, boxes);
    if (count < best.count) best = { control, count };
  }
  return best;
}

/** A quadratic curve: where it starts, the point it bends toward, where it ends. */
interface Curve {
  readonly a: Point;
  readonly c: Point;
  readonly b: Point;
}

/** The curve that is left between `from` and `to` of a curve: where it starts, its control and where it ends. */
function slice({ a, c, b }: Curve, from: number, to: number): { start: Point; control: Point; end: Point } {
  const [start, end] = [at(a, c, b, from), at(a, c, b, to)];
  const slope = { x: (1 - from) * (c.x - a.x) + from * (b.x - c.x), y: (1 - from) * (c.y - a.y) + from * (b.y - c.y) };
  return { start, end, control: { x: start.x + (to - from) * slope.x, y: start.y + (to - from) * slope.y } };
}

/** How far along the curve it leaves a box: the first (`first`) or the last (`!first`) point of it outside the box. */
function leaves({ a, c, b }: Curve, box: Box | undefined, first: boolean): number {
  if (!box) return first ? 0 : 1;
  const edge = { ...box, w: box.w + 2, h: box.h + 2 };
  for (let step = 0; step <= 100; step += 1) {
    const t = first ? step / 100 : 1 - step / 100;
    const point = at(a, c, b, t);
    if (Math.abs(point.x - edge.x) * 2 >= edge.w || Math.abs(point.y - edge.y) * 2 >= edge.h) return t;
  }
  return first ? 0 : 1;
}

/** Where a line may leave a chip: its middle, or the middle of one of its two ends, where no note hangs. */
function starts(chip: Box | undefined, at: Point): Point[] {
  return chip ? [at, { x: chip.x - chip.w / 2, y: chip.y }, { x: chip.x + chip.w / 2, y: chip.y }] : [at];
}

/** The boxes within reach of a line from `a` to `b`. */
function within(others: readonly Box[], a: Point, b: Point): Box[] {
  return others.filter((box) => box.x + box.w / 2 + CLEAR > Math.min(a.x, b.x) - 260 && box.x - box.w / 2 - CLEAR < Math.max(a.x, b.x) + 260
    && box.y + box.h / 2 + CLEAR > Math.min(a.y, b.y) - 260 && box.y - box.h / 2 - CLEAR < Math.max(a.y, b.y) + 260);
}

/** How a line goes: where it starts and ends, the control of its bend, and how many sampled points still touch a box. */
export interface Plan {
  readonly from: Point;
  readonly to: Point;
  readonly control: Point;
  readonly count: number;
}

/**
 * The best way for a line from `a` to `b`: it starts at the middle of its chip, or at a side of it when a note hangs under the
 * chip where the middle would run, and ends the same way, bent around the boxes in its way (`others`, the notes of its own
 * two ends among them). The way that touches the fewest wins; the middle is kept when it ties.
 */
export function plan(a: Point, b: Point, others: readonly Box[], chips: { readonly from?: Box; readonly to?: Box; readonly tries?: number } = {}): Plan {
  const near = within(others, a, b);
  let best: (Plan & { readonly side: number }) | undefined;
  for (const [i, from] of starts(chips.from, a).entries()) {
    for (const [j, to] of starts(chips.to, b).entries()) {
      const bent = bendOf(from, to, near, chips.tries);
      const side = Number(i > 0) + Number(j > 0);
      if (!best || bent.count < best.count || (bent.count === best.count && side < best.side)) best = { from, to, control: bent.control, count: bent.count, side };
    }
  }
  return best ?? { from: a, to: b, control: { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 }, count: 0 };
}

/**
 * The route of a line from `a` to `b`, drawn from the edge of one chip to the edge of the other (`chips`), never under them,
 * and bent around every box in `others` (the «sabe» notes of its own two ends included).
 */
export function route(a: Point, b: Point, others: readonly Box[], chips: { readonly from?: Box; readonly to?: Box; readonly tries?: number } = {}): Route {
  const way = plan(a, b, others, chips);
  const curve = { a: way.from, c: way.control, b: way.to };
  const [from, to] = [leaves(curve, chips.from, true), leaves(curve, chips.to, false)];
  const cut = to > from + 0.02 ? slice(curve, from, to) : { start: way.from, control: way.control, end: way.to };
  const middle = at(cut.start, cut.control, cut.end, 0.5);
  const round = (value: number): number => Math.round(value * 10) / 10;
  return {
    d: `M ${round(cut.start.x)} ${round(cut.start.y)} Q ${round(cut.control.x)} ${round(cut.control.y)} ${round(cut.end.x)} ${round(cut.end.y)}`,
    x: round(middle.x),
    y: round(middle.y),
  };
}
