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
const SAMPLES = 48;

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

/** How far from a box the points a detour goes round it stand. */
const AROUND = 16;
/** The most a corner of a detour is rounded by, and how far apart the points of a detour are drawn. */
const ROUND = 18;
const PACE = 5;

function lengthOf(path: readonly Point[]): number {
  return path.reduce((sum, point, at) => (at ? sum + Math.hypot(point.x - path[at - 1].x, point.y - path[at - 1].y) : 0), 0);
}

/** How many points of a path fall on a box in the way. */
function touching(path: readonly Point[], boxes: readonly Box[]): number {
  return path.filter((point) => boxes.some((box) => inside(point, box))).length;
}

/** Whether the segment from `a` to `b` goes through the box (kept `CLEAR` away from it). */
function crosses(a: Point, b: Point, box: Box): boolean {
  const [left, right] = [box.x - box.w / 2 - CLEAR + 0.01, box.x + box.w / 2 + CLEAR - 0.01];
  const [top, bottom] = [box.y - box.h / 2 - CLEAR + 0.01, box.y + box.h / 2 + CLEAR - 0.01];
  let [t0, t1] = [0, 1];
  const [dx, dy] = [b.x - a.x, b.y - a.y];
  for (const [p, q] of [[-dx, a.x - left], [dx, right - a.x], [-dy, a.y - top], [dy, bottom - a.y]]) {
    if (p === 0) {
      if (q < 0) return false;
    } else {
      const r = q / p;
      if (p < 0) t0 = Math.max(t0, r);
      else t1 = Math.min(t1, r);
      if (t0 > t1) return false;
    }
  }
  return true;
}

/** The corners of the boxes, `AROUND` outside them: the places a line that must go round them turns at. */
function turns(boxes: readonly Box[]): Point[] {
  return boxes.flatMap((box) => [-1, 1].flatMap((sx) => [-1, 1].map((sy) => ({ x: box.x + sx * (box.w / 2 + AROUND), y: box.y + sy * (box.h / 2 + AROUND) }))))
    .filter((corner, at, all) => !boxes.some((box) => inside(corner, box)) && all.findIndex((other) => other.x === corner.x && other.y === corner.y) === at);
}

/** The points of a polyline every `PACE` pixels, its corners rounded where the segments on both sides are long enough. */
function rounded(way: readonly Point[], radius: number): Point[] {
  const path: Point[] = [way[0]];
  const toward = (from: Point, to: Point, distance: number): Point => {
    const length = Math.hypot(to.x - from.x, to.y - from.y) || 1;
    return { x: from.x + ((to.x - from.x) * distance) / length, y: from.y + ((to.y - from.y) * distance) / length };
  };
  const line = (to: Point): void => {
    const from = path[path.length - 1];
    const steps = Math.max(1, Math.ceil(Math.hypot(to.x - from.x, to.y - from.y) / PACE));
    for (let step = 1; step <= steps; step += 1) path.push({ x: from.x + ((to.x - from.x) * step) / steps, y: from.y + ((to.y - from.y) * step) / steps });
  };
  for (let at = 1; at < way.length - 1; at += 1) {
    const [before, corner, after] = [way[at - 1], way[at], way[at + 1]];
    const reach = Math.min(radius, Math.hypot(corner.x - before.x, corner.y - before.y) / 2, Math.hypot(after.x - corner.x, after.y - corner.y) / 2);
    const [start, end] = [toward(corner, before, reach), toward(corner, after, reach)];
    line(start);
    for (let step = 1; step <= 8; step += 1) {
      const t = step / 8;
      path.push({ x: (1 - t) * (1 - t) * start.x + 2 * (1 - t) * t * corner.x + t * t * end.x, y: (1 - t) * (1 - t) * start.y + 2 * (1 - t) * t * corner.y + t * t * end.y });
    }
  }
  line(way[way.length - 1]);
  return path;
}

/** The shortest way round the boxes from one of `froms` to one of `tos` (each with what it costs to leave or enter there), or null. */
function shortestWay(froms: readonly { point: Point; cost: number }[], tos: readonly { point: Point; cost: number }[], boxes: readonly Box[]): Point[] | null {
  const spots: Point[] = [...froms.map((entry) => entry.point), ...tos.map((entry) => entry.point), ...turns(boxes)];
  const nodes = froms.length + tos.length;
  const cost = new Array<number>(spots.length).fill(Infinity);
  const back = new Array<number>(spots.length).fill(-1);
  const done = new Array<boolean>(spots.length).fill(false);
  froms.forEach((entry, at) => (cost[at] = entry.cost));
  for (;;) {
    let at = -1;
    spots.forEach((_, index) => {
      if (!done[index] && cost[index] < Infinity && (at < 0 || cost[index] < cost[at])) at = index;
    });
    if (at < 0) return null;
    done[at] = true;
    const target = at >= froms.length && at < nodes ? at - froms.length : -1;
    if (target >= 0) {
      const way: Point[] = [];
      for (let step = at; step >= 0; step = back[step]) way.unshift(spots[step]);
      return way;
    }
    spots.forEach((spot, other) => {
      if (done[other] || (other < froms.length)) return;
      const length = Math.hypot(spot.x - spots[at].x, spot.y - spots[at].y);
      const extra = other >= froms.length && other < nodes ? tos[other - froms.length].cost : 0;
      if (cost[at] + length + extra < cost[other] && !boxes.some((box) => crosses(spots[at], spot, box))) {
        cost[other] = cost[at] + length + extra;
        back[other] = at;
      }
    });
  }
}

/**
 * A path from the places a line may leave its chip to those it may enter the other by, round every box in the way: the shortest
 * that keeps `CLEAR` from all of them, its corners rounded. Tried only when no bend of the line does that, as with a root joined to
 * many that are joined among themselves. Null when there is no way.
 */
export function detour(froms: readonly Point[], tos: readonly Point[], boxes: readonly Box[]): Point[] | null {
  const [first, last] = [froms[0], tos[0]];
  const near = within(boxes, first, last);
  const weighed = (points: readonly Point[]): { point: Point; cost: number }[] => points.map((point, at) => ({ point, cost: at ? 24 : 0 }));
  const way = shortestWay(weighed(froms), weighed(tos), near);
  if (!way) return null;
  const path = rounded(way, ROUND);
  return touching(path, near) === 0 ? path : rounded(way, 0);
}

/** The shortest detour from any of the places a line may leave its chip to any of those it may enter the other by. */
function shortestDetour(a: Point, b: Point, others: readonly Box[], chips: { readonly from?: Box; readonly to?: Box }): Point[] | null {
  return detour(starts(chips.from, a), starts(chips.to, b), others);
}

/** The part of a path that lies outside the chips it starts and ends in, drawn as a polyline. */
function trimmed(path: readonly Point[], chips: { readonly from?: Box; readonly to?: Box }): Point[] {
  const out = (point: Point, chip: Box | undefined): boolean => !chip || Math.abs(point.x - chip.x) * 2 >= chip.w + 2 || Math.abs(point.y - chip.y) * 2 >= chip.h + 2;
  let [first, last] = [0, path.length - 1];
  while (first < last && !out(path[first], chips.from)) first += 1;
  while (last > first && !out(path[last], chips.to)) last -= 1;
  return path.slice(first, last + 1);
}

function round(value: number): number {
  return Math.round(value * 10) / 10;
}

/** The route of a detour: its polyline and the point halfway along it, where its words sit. */
function detoured(path: readonly Point[]): Route {
  const half = lengthOf(path) / 2;
  let [walked, middle] = [0, path[Math.floor(path.length / 2)]];
  for (let at = 1; at < path.length; at += 1) {
    const step = Math.hypot(path[at].x - path[at - 1].x, path[at].y - path[at - 1].y);
    if (walked + step >= half) {
      const ratio = step ? (half - walked) / step : 0;
      middle = { x: path[at - 1].x + (path[at].x - path[at - 1].x) * ratio, y: path[at - 1].y + (path[at].y - path[at - 1].y) * ratio };
      break;
    }
    walked += step;
  }
  return { d: `M ${path.map((point) => `${round(point.x)} ${round(point.y)}`).join(' L ')}`, x: round(middle.x), y: round(middle.y) };
}

/**
 * The route of a line from `a` to `b`, drawn from the edge of one chip to the edge of the other (`chips`), never under them,
 * and bent around every box in `others` (the «sabe» notes of its own two ends included). When no bend leaves them all clear
 * it goes round them by the shortest way, its corners rounded, so that it never runs through a chip or a note.
 */
export function route(a: Point, b: Point, others: readonly Box[], chips: { readonly from?: Box; readonly to?: Box; readonly tries?: number } = {}): Route {
  const way = plan(a, b, others, chips);
  if (way.count > 0) {
    const around = shortestDetour(a, b, others, chips);
    if (around) return detoured(trimmed(around, chips));
  }
  const curve = { a: way.from, c: way.control, b: way.to };
  const [from, to] = [leaves(curve, chips.from, true), leaves(curve, chips.to, false)];
  const cut = to > from + 0.02 ? slice(curve, from, to) : { start: way.from, control: way.control, end: way.to };
  const middle = at(cut.start, cut.control, cut.end, 0.5);
  return {
    d: `M ${round(cut.start.x)} ${round(cut.start.y)} Q ${round(cut.control.x)} ${round(cut.control.y)} ${round(cut.end.x)} ${round(cut.end.y)}`,
    x: round(middle.x),
    y: round(middle.y),
  };
}
