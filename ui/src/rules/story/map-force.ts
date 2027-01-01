import { plan } from './map-routes';

// Plain TypeScript, no framework: where «Todo» and «Un capítulo» put the roots that are tied to others. The result depends only
// on the roots and their ties, never on the order they come in: the same data gives the same map, every time.

/** A root to place: its box (the chip and the note that hangs under it), and where it ends up, by the centre of the box. */
export interface Body {
  readonly id: string;
  /** The one the others settle around: at most one. */
  readonly middle: boolean;
  readonly w: number;
  readonly h: number;
  /** The chip alone, at the top of the box, and the note under it (0 by 0 when there is none). */
  readonly chip: { readonly w: number; readonly h: number };
  readonly note: { readonly w: number; readonly h: number };
  x: number;
  y: number;
}

interface Rect {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
}

/** The chip of a body: where its lines start and end. */
function chipOf(body: Body): Rect {
  return { x: body.x, y: body.y - body.h / 2 + body.chip.h / 2, w: body.chip.w, h: body.chip.h };
}

function noteOf(body: Body): Rect[] {
  return body.note.h ? [{ x: body.x, y: body.y + body.h / 2 - body.note.h / 2, w: body.note.w, h: body.note.h }] : [];
}

/** A tie between two bodies. A tie that is drawn as a line also counts when crossings are weighed. */
export interface Tie {
  readonly a: string;
  readonly b: string;
  readonly drawn: boolean;
  /** How wide the words on its line are, when it has any: its two ends leave them that room. */
  readonly label?: number;
}

/** The air kept between two boxes. */
const GAP = 12;
/** The air kept between a root and the ones it goes next to, so that the dots of its links are seen. */
const LINK = 60;
/** The height of the words on a line. */
const LABEL_HEIGHT = 16;
const STEPS = 260;
const SWAP_ROUNDS = 6;
const STARTS = 24;
const NUDGE_ROUNDS = 4;
const NUDGES: readonly [number, number][] = [[40, 0], [-40, 0], [0, 40], [0, -40], [28, 28], [-28, 28], [28, -28], [-28, -28]];
const PACK_GAP = 36;
/** How many times a drawing wider than the room is settled again in a taller one. */
const WIDTH_TRIES = 3;
/** How many pixels of line weigh as much as one crossing when two drawings are compared. */
const LENGTH_WEIGHT = 700;

interface Point {
  readonly x: number;
  readonly y: number;
}

/** The part of the map a settled drawing may take, by its width and height. */
export interface Room {
  readonly width: number;
  readonly height: number;
}

/** How many tidy rounds the overlap pass may take before it gives the bodies up as they are. */
const UNCROWD_ROUNDS = 160;

/** How far into each other two boxes reach, counting the air between them and the words of the line that joins them, if it has any. */
function overlap(a: Body, b: Body, label = 0): Point {
  const [wide, high] = label ? [label + GAP, LABEL_HEIGHT + GAP] : [GAP / 2, GAP / 2];
  return { x: (a.w + b.w) / 2 + wide - Math.abs(a.x - b.x), y: (a.h + b.h) / 2 + high - Math.abs(a.y - b.y) };
}

/** How wide the words between two bodies are: 0 when no line with words joins them. */
function labelsOf(ties: readonly Tie[]): (a: Body, b: Body) => number {
  const wide = new Map(ties.flatMap((tie) => (tie.drawn && tie.label ? [[`${tie.a}|${tie.b}`, tie.label] as const] : [])));
  return (a, b) => wide.get(`${a.id}|${b.id}`) ?? wide.get(`${b.id}|${a.id}`) ?? 0;
}

/** What each body is tied to, by id, in the same order whatever order the ties come in. */
function adjacency(bodies: readonly Body[], ties: readonly Tie[]): Map<string, string[]> {
  const next = new Map<string, string[]>(bodies.map((body) => [body.id, []]));
  for (const { a, b } of ties) {
    next.get(a)?.push(b);
    next.get(b)?.push(a);
  }
  for (const list of next.values()) list.sort((p, q) => (p < q ? -1 : 1));
  return next;
}

/** The ids reached from `first` breadth first, the ones tied to the most tied first. */
function walk(first: string, next: ReadonlyMap<string, readonly string[]>, seen: Set<string>): string[] {
  const queue = [first];
  seen.add(first);
  const degree = (id: string): number => next.get(id)?.length ?? 0;
  for (const id of queue) {
    for (const other of [...(next.get(id) ?? [])].sort((p, q) => degree(q) - degree(p) || (p < q ? -1 : 1))) {
      if (!seen.has(other)) {
        seen.add(other);
        queue.push(other);
      }
    }
  }
  return queue;
}

/** Bodies in the order that keeps what is tied close at the start: breadth first from the most tied, ties broken by id. */
function startOrder(bodies: readonly Body[], ties: readonly Tie[]): Body[] {
  const next = adjacency(bodies, ties);
  const byId = new Map(bodies.map((body) => [body.id, body]));
  const degree = (id: string): number => next.get(id)?.length ?? 0;
  const seen = new Set<string>();
  const roots = [...bodies].sort((p, q) => degree(q.id) - degree(p.id) || (p.id < q.id ? -1 : 1));
  return roots.flatMap((first) => (seen.has(first.id) ? [] : walk(first.id, next, seen))).flatMap((id) => byId.get(id) ?? []);
}

/** Puts the bodies on a spiral, in the order that keeps the tied ones together, so that the forces start from a fair place. */
function spiral(order: readonly Body[], room: Room, start: number): void {
  const golden = Math.PI * (3 - Math.sqrt(5));
  const spread = Math.sqrt((room.width * room.height) / Math.max(1, order.length)) * 0.55;
  order.forEach((body, at) => {
    const radius = spread * Math.sqrt(at + 0.5);
    body.x = radius * Math.cos(at * golden + start * 0.9) * (room.width / room.height) ** 0.5;
    body.y = radius * Math.sin(at * golden + start * 0.9) / (room.width / room.height) ** 0.5;
  });
}

/** One round of forces: the bodies push one another apart, the ties pull their two ends together, the middle pulls everything in. */
function push(bodies: readonly Body[], ties: readonly Tie[], k: number, heat: number): void {
  const byId = new Map(bodies.map((body) => [body.id, body]));
  const move = new Map<string, Point>(bodies.map((body) => [body.id, { x: 0, y: 0 }]));
  const add = (id: string, dx: number, dy: number): void => {
    const was = move.get(id) ?? { x: 0, y: 0 };
    move.set(id, { x: was.x + dx, y: was.y + dy });
  };
  bodies.forEach((p, at) => {
    for (const q of bodies.slice(at + 1)) {
      const [dx, dy] = [p.x - q.x, p.y - q.y];
      const d = Math.max(1, Math.hypot(dx, dy));
      // The push counts the air between the two boxes along the line that joins them, not between their centres.
      const reach = (body: Body): number => Math.min(body.w / 2 / Math.max(0.05, Math.abs(dx / d)), body.h / 2 / Math.max(0.05, Math.abs(dy / d)));
      const force = (k * k) / Math.max(8, d - reach(p) - reach(q) + k * 0.5);
      add(p.id, (dx / d) * force, (dy / d) * force);
      add(q.id, (-dx / d) * force, (-dy / d) * force);
    }
  });
  for (const tie of ties) {
    const [p, q] = [byId.get(tie.a), byId.get(tie.b)];
    if (!p || !q) continue;
    const [dx, dy] = [p.x - q.x, p.y - q.y];
    const d = Math.max(1, Math.hypot(dx, dy));
    const force = (d * d) / k;
    add(p.id, (-dx / d) * force, (-dy / d) * force);
    add(q.id, (dx / d) * force, (dy / d) * force);
  }
  for (const body of bodies) {
    if (body.middle) {
      [body.x, body.y] = [0, 0];
      continue;
    }
    const { x, y } = move.get(body.id) ?? { x: 0, y: 0 };
    const length = Math.max(1, Math.hypot(x, y));
    const step = Math.min(length, heat);
    body.x += (x / length) * step - body.x * 0.012;
    body.y += (y / length) * step - body.y * 0.012;
  }
}

/** Pushes overlapping boxes apart, along the side that has the least to move, until none touches another. */
function uncrowd(bodies: readonly Body[], ties: readonly Tie[]): void {
  const label = labelsOf(ties);
  for (let round = 0; round < UNCROWD_ROUNDS; round += 1) {
    let moved = false;
    bodies.forEach((p, at) => {
      for (const q of bodies.slice(at + 1)) {
        const room = overlap(p, q, label(p, q));
        if (room.x <= 0 || room.y <= 0) continue;
        moved = true;
        // The wider the room a side has, the cheaper it is to push apart along the other; the side with the least overlap moves.
        if (room.x < room.y) {
          const sign = p.x === q.x ? (p.id < q.id ? -1 : 1) : Math.sign(p.x - q.x);
          p.x += (sign * room.x) / 2;
          q.x -= (sign * room.x) / 2;
        } else {
          const sign = p.y === q.y ? (p.id < q.id ? -1 : 1) : Math.sign(p.y - q.y);
          p.y += (sign * room.y) / 2;
          q.y -= (sign * room.y) / 2;
        }
      }
    });
    if (!moved) return;
  }
}

function crosses(p1: Point, p2: Point, p3: Point, p4: Point): boolean {
  const side = (a: Point, b: Point, c: Point): number => Math.sign((b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x));
  return side(p1, p2, p3) * side(p1, p2, p4) < 0 && side(p3, p4, p1) * side(p3, p4, p2) < 0;
}

/** Whether the straight line from `a` to `b` goes through the box. */
function through(a: Point, b: Point, box: Rect): boolean {
  const [hw, hh] = [box.w / 2 + 4, box.h / 2 + 4];
  const corners: Point[] = [{ x: box.x - hw, y: box.y - hh }, { x: box.x + hw, y: box.y - hh }, { x: box.x + hw, y: box.y + hh }, { x: box.x - hw, y: box.y + hh }];
  const inside = (p: Point): boolean => Math.abs(p.x - box.x) < hw && Math.abs(p.y - box.y) < hh;
  return inside(a) || inside(b) || corners.some((corner, at) => crosses(a, b, corner, corners[(at + 1) % 4]));
}

/**
 * What a drawing costs the eye: every pair of lines that cross, and every line through a chip or a note that is not at its
 * ends (twice as much). A line runs from the chip at one end to the chip at the other, so the note under its own end counts.
 */
export function crossings(bodies: readonly Body[], ties: readonly Tie[]): number {
  const byId = new Map(bodies.map((body) => [body.id, body]));
  const lines = ties.filter((tie) => tie.drawn).flatMap((tie) => {
    const [a, b] = [byId.get(tie.a), byId.get(tie.b)];
    return a && b ? [{ a, b, from: chipOf(a), to: chipOf(b) }] : [];
  });
  let total = 0;
  lines.forEach((line, at) => {
    for (const other of lines.slice(at + 1)) {
      if (line.a === other.a || line.a === other.b || line.b === other.a || line.b === other.b) continue;
      if (crosses(line.from, line.to, other.from, other.to)) total += 1;
    }
    for (const body of bodies) {
      const ends = body === line.a || body === line.b;
      const boxes = ends ? noteOf(body) : [chipOf(body), ...noteOf(body)];
      total += 2 * boxes.filter((box) => through(line.from, line.to, box)).length;
    }
  });
  return total;
}

/**
 * What the lines will cost the eye once they are routed around the boxes in their way: how many samples of them still touch
 * one, besides the crossings. The dearer measure, which settles between the starts; `crossings` is the cheap one for swaps.
 */
function routed(bodies: readonly Body[], ties: readonly Tie[]): number {
  const byId = new Map(bodies.map((body) => [body.id, body]));
  let total = crossings(bodies, ties.map((tie) => ({ ...tie, drawn: tie.drawn })));
  for (const tie of ties.filter((item) => item.drawn)) {
    const [a, b] = [byId.get(tie.a), byId.get(tie.b)];
    if (!a || !b) continue;
    const boxes = bodies.flatMap((body) => (body === a || body === b ? noteOf(body) : [chipOf(body), ...noteOf(body)]));
    total += plan(chipOf(a), chipOf(b), boxes, { from: chipOf(a), to: chipOf(b) }).count;
  }
  return total;
}

/** Moves each body a little, in the eight directions, wherever that leaves fewer crossings and no box over another. */
function refine(bodies: readonly Body[], ties: readonly Tie[]): void {
  const label = labelsOf(ties);
  const touches = (p: Body, q: Body): boolean => {
    const room = overlap(p, q, label(p, q));
    return room.x > 0 && room.y > 0;
  };
  let best = crossings(bodies, ties);
  for (let round = 0; round < NUDGE_ROUNDS && best > 0; round += 1) {
    let better = false;
    for (const body of bodies) {
      for (const [dx, dy] of NUDGES) {
        const [x, y] = [body.x, body.y];
        [body.x, body.y] = [x + dx, y + dy];
        const now = bodies.some((other) => other !== body && touches(body, other)) ? Infinity : crossings(bodies, ties);
        if (now < best) {
          best = now;
          better = true;
        } else [body.x, body.y] = [x, y];
      }
    }
    if (!better) break;
  }
}

/** Swaps two places when that leaves fewer crossings; the boxes must not collide afterwards. Rounds repeat while they help. */
function tidy(bodies: readonly Body[], ties: readonly Tie[]): void {
  let best = crossings(bodies, ties);
  for (let round = 0; round < SWAP_ROUNDS && best > 0; round += 1) {
    let better = false;
    bodies.forEach((p, at) => {
      for (const q of bodies.slice(at + 1)) {
        if (best === 0) return;
        if (p.middle || q.middle || Math.abs(p.w - q.w) > 40 || Math.abs(p.h - q.h) > 14) continue;
        [p.x, q.x, p.y, q.y] = [q.x, p.x, q.y, p.y];
        const now = crossings(bodies, ties);
        if (now < best) {
          best = now;
          better = true;
        } else [p.x, q.x, p.y, q.y] = [q.x, p.x, q.y, p.y];
      }
    });
    if (!better) break;
  }
}

/** The room a settled drawing starts from: about twice what its boxes cover, as wide against tall as `aspect`. */
function roomFor(bodies: readonly Body[], aspect: number, loose: number): Room {
  const area = bodies.reduce((sum, body) => sum + (body.w + 30) * (body.h + 40), 0) * 2.2 * loose;
  const height = Math.sqrt(area / aspect);
  return { width: Math.max(280, Math.round(height * aspect)), height: Math.max(160, Math.round(height)) };
}

function settle(bodies: readonly Body[], ties: readonly Tie[], shape: { aspect: number; loose: number; limit: number }): void {
  let { aspect } = shape;
  // A drawing wider than the room is made again in a taller one, so that no root or note reaches past the sides; a few tries, the same every time.
  for (let attempt = 0; attempt < WIDTH_TRIES; attempt += 1) {
    settleOnce(bodies, ties, { aspect, loose: shape.loose, limit: shape.limit });
    const box = bounds(bodies);
    const width = box.right - box.left;
    if (width <= shape.limit) return;
    aspect *= (shape.limit / width) * 0.9;
  }
}

/** One go at settling: the best of several starts in a room as wide against tall as `aspect`. */
function settleOnce(bodies: readonly Body[], ties: readonly Tie[], { aspect, loose, limit }: { aspect: number; loose: number; limit: number }): void {
  const room = roomFor(bodies, aspect, loose);
  const sorted = [...bodies].sort((a, b) => (a.id < b.id ? -1 : 1));
  let best: { cost: number; length: number; at: [number, number][] } | undefined;
  // Several starts, the same every time: the forces find different places from each, and the one that costs least stays.
  for (let start = 0; start < STARTS; start += 1) {
    spiral(startOrder(sorted, ties), room, start);
    const k = Math.sqrt((room.width * room.height) / Math.max(1, sorted.length)) * 0.8;
    for (let step = 0; step < STEPS; step += 1) push(sorted, ties, k, (room.width / 8) * (1 - step / STEPS) + 1);
    uncrowd(sorted, ties);
    tidy(sorted, ties);
    uncrowd(sorted, ties);
    refine(sorted, ties);
    const cost = routed(sorted, ties);
    // A long line counts too (about one crossing for each LENGTH_WEIGHT pixels), so the tied roots end close and a line need not go round.
    const length = tieLength(sorted, ties);
    if (!best || cost + length / LENGTH_WEIGHT < best.cost + best.length / LENGTH_WEIGHT) best = { cost, length, at: sorted.map((body) => [body.x, body.y]) };
    // A drawing no line of which crosses or touches anything is final: the first one found stays, as it always did.
    if (cost === 0) break;
  }
  best?.at.forEach(([x, y], at) => [sorted[at].x, sorted[at].y] = [x, y]);
  recentre(sorted);
  levelOut(sorted, ties, best?.cost ?? 0, limit);
}

/** The sum of the distances between the chips of the ties drawn. */
function tieLength(bodies: readonly Body[], ties: readonly Tie[]): number {
  const byId = new Map(bodies.map((body) => [body.id, body]));
  return ties.reduce((sum, tie) => {
    const [a, b] = [byId.get(tie.a), byId.get(tie.b)];
    return tie.drawn && a && b ? sum + Math.hypot(a.x - b.x, a.y - b.y) : sum;
  }, 0);
}

/** Turns the group so that its longest stretch runs across, as the map is wider than tall, when that costs no more lines. */
function levelOut(bodies: readonly Body[], ties: readonly Tie[], cost: number, limit: number): void {
  const was = bodies.map((body): [number, number] => [body.x, body.y]);
  const sum = bodies.reduce((total, { x, y }) => ({ xx: total.xx + x * x, xy: total.xy + x * y, yy: total.yy + y * y }), { xx: 0, xy: 0, yy: 0 });
  const turn = -0.5 * Math.atan2(2 * sum.xy, sum.xx - sum.yy);
  if (Math.abs(turn) < 0.05) return;
  for (const body of bodies) [body.x, body.y] = [Math.round(body.x * Math.cos(turn) - body.y * Math.sin(turn)), Math.round(body.x * Math.sin(turn) + body.y * Math.cos(turn))];
  uncrowd(bodies, ties);
  const turned = bounds(bodies);
  if (routed(bodies, ties) > cost || turned.right - turned.left > limit) bodies.forEach((body, at) => [body.x, body.y] = was[at]);
}

function recentre(bodies: readonly Body[]): void {
  const box = bounds(bodies);
  const [cx, cy] = [(box.left + box.right) / 2, (box.top + box.bottom) / 2];
  for (const body of bodies) {
    body.x = Math.round(body.x - cx);
    body.y = Math.round(body.y - cy);
  }
}

/** The groups of bodies a tie joins, the largest first; the order within them and between equals goes by id. */
function groupsOf(bodies: readonly Body[], ties: readonly Tie[]): Body[][] {
  const next = adjacency(bodies, ties);
  const byId = new Map(bodies.map((body) => [body.id, body]));
  const seen = new Set<string>();
  const groups = [...bodies].sort((p, q) => (p.id < q.id ? -1 : 1)).flatMap((first) => (seen.has(first.id) ? [] : [walk(first.id, next, seen).flatMap((id) => byId.get(id) ?? [])]));
  return groups.sort((p, q) => q.length - p.length || (p[0].id < q[0].id ? -1 : 1));
}

/** Packs the settled groups in rows no wider than `limit`, the largest first; the whole ends centred on x = 0, its top at y = 0. */
function pack(groups: readonly Body[][], limit: number): void {
  const sized = groups.map((group) => ({ group, box: bounds(group) }));
  const widest = Math.max(limit, ...sized.map(({ box }) => box.right - box.left));
  const rows: { items: typeof sized; width: number; height: number }[] = [];
  for (const item of sized) {
    const width = item.box.right - item.box.left;
    const row = rows[rows.length - 1];
    if (row && row.width + PACK_GAP + width <= widest) {
      row.items.push(item);
      row.width += PACK_GAP + width;
      row.height = Math.max(row.height, item.box.bottom - item.box.top);
    } else rows.push({ items: [item], width, height: item.box.bottom - item.box.top });
  }
  let top = 0;
  for (const row of rows) {
    let left = -row.width / 2;
    for (const { group, box } of row.items) {
      for (const body of group) [body.x, body.y] = [body.x - box.left + left, body.y - box.top + top];
      left += box.right - box.left + PACK_GAP;
    }
    top += row.height + PACK_GAP;
  }
}

/** The line segments of the ties drawn, between bodies already placed, from chip to chip. */
function segments(ties: readonly Tie[], placed: ReadonlyMap<string, Body>): [Point, Point][] {
  return ties.flatMap((tie) => {
    const [a, b] = [placed.get(tie.a), placed.get(tie.b)];
    return tie.drawn && a && b ? [[chipOf(a), chipOf(b)] as [Point, Point]] : [];
  });
}

/** What a root is placed among: the roots already placed, the lines between them, the ones it is tied to and half the room. */
interface Near {
  readonly placed: ReadonlyMap<string, Body>;
  readonly lines: readonly [Point, Point][];
  readonly joined: readonly Body[];
  readonly half: number;
}

function free(box: Body, { placed, lines, joined }: Near): boolean {
  for (const other of placed.values()) {
    const into = overlap(box, other);
    const air = joined.includes(other) ? LINK : 0;
    if (into.x + air > 0 && into.y + air > 0) return false;
  }
  const boxes = [chipOf(box), ...noteOf(box)];
  return !lines.some(([a, b]) => boxes.some((rect) => through(a, b, rect)));
}

/** The free place nearest to the roots it is tied to, searched ring by ring, each from above, where no note hangs: the first that touches no box and no line. */
function nearest(body: Body, near: Near): Point {
  const { joined } = near;
  const target = { x: joined.reduce((sum, other) => sum + other.x, 0) / joined.length, y: joined.reduce((sum, other) => sum + other.y, 0) / joined.length };
  for (let radius = 0; radius < 4000; radius += 16) {
    const count = radius === 0 ? 1 : Math.max(8, Math.round((radius * Math.PI * 2) / 40));
    for (let at = 0; at < count; at += 1) {
      const angle = (at / count) * Math.PI * 2 - Math.PI / 2;
      const spot = { x: Math.round(target.x + radius * 1.3 * Math.cos(angle)), y: Math.round(target.y + radius * Math.sin(angle)) };
      if (Math.abs(spot.x) + body.w / 2 <= near.half && free({ ...body, ...spot }, near)) return spot;
    }
  }
  return target;
}

/**
 * Places every body. The roots joined by a line the map draws are settled by the forces, each group of them on its own and the
 * groups packed in rows no wider than the room, or all of them around the one in the middle. Every other root with a tie goes
 * next to the roots it is tied to, the most tied first, in the nearest place that touches no root and no line; a root tied to
 * nothing placed is left where it is, and its id comes back in the list, for the caller to put in a block.
 */
export function arrange(bodies: readonly Body[], given: readonly Tie[], room: Room, attach = true): string[] {
  // The same ties in any order give the same map: the forces add up in the same order.
  const ties = [...given].sort((p, q) => (p.a === q.a ? (p.b < q.b ? -1 : 1) : p.a < q.a ? -1 : 1));
  const drawn = ties.filter((tie) => tie.drawn);
  const lined = new Set(drawn.flatMap((tie) => [tie.a, tie.b]));
  const core = bodies.filter((body) => body.middle || lined.has(body.id));
  const held = [...drawn, ...holds(core, drawn)];
  const groups = groupsOf(core, held);
  for (const group of groups) settle(group, held.filter((tie) => group.some((body) => body.id === tie.a)), { aspect: room.width / room.height, loose: attach ? 1.8 : 1, limit: room.width * 0.92 });
  pack(groups, room.width);
  const placed = new Map(core.map((body) => [body.id, body]));
  const lines = segments(drawn, placed);
  const rest = bodies.filter((body) => !placed.has(body.id)).sort((a, b) => (a.id < b.id ? -1 : 1));
  if (!attach) return rest.map((body) => body.id);
  const near = (body: Body): Body[] => ties.flatMap((tie) => (tie.a === body.id ? [placed.get(tie.b)] : tie.b === body.id ? [placed.get(tie.a)] : [])).filter((other): other is Body => other !== undefined);
  for (;;) {
    const waiting = rest.filter((body) => !placed.has(body.id)).map((body) => ({ body, joined: near(body) })).filter((entry) => entry.joined.length);
    if (!waiting.length) break;
    waiting.sort((p, q) => q.joined.length - p.joined.length || (p.body.id < q.body.id ? -1 : 1));
    const { body, joined } = waiting[0];
    const spot = nearest(body, { placed, lines, joined, half: room.width * 0.5 });
    [body.x, body.y] = [spot.x, spot.y];
    placed.set(body.id, body);
    lines.push(...joined.map((other): [Point, Point] => [chipOf(body), chipOf(other)]));
  }
  return rest.filter((body) => !placed.has(body.id)).map((body) => body.id);
}

/** What holds every group around the body in the middle, when there is one: a tie, never drawn, to each root no line joins to it. */
function holds(core: readonly Body[], drawn: readonly Tie[]): Tie[] {
  const middle = core.find((body) => body.middle)?.id;
  if (middle === undefined) return [];
  const joined = new Set(drawn.filter((tie) => tie.a === middle || tie.b === middle).flatMap((tie) => [tie.a, tie.b]));
  return core.filter((body) => body.id !== middle && !joined.has(body.id)).map((body) => ({ a: middle, b: body.id, drawn: false }));
}

/** The box the bodies take. */
export function bounds(bodies: readonly Body[]): { left: number; right: number; top: number; bottom: number } {
  return bodies.reduce(
    (box, body) => ({ left: Math.min(box.left, body.x - body.w / 2), right: Math.max(box.right, body.x + body.w / 2), top: Math.min(box.top, body.y - body.h / 2), bottom: Math.max(box.bottom, body.y + body.h / 2) }),
    { left: Infinity, right: -Infinity, top: Infinity, bottom: -Infinity },
  );
}
