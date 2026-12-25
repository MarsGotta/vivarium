import { es, fill } from '../../copy/es';
import type { MapEdge, MapFact, MapNode, MapView, RootSummary, RootType } from '../../engine/bindings';
import { arrange, type Body, bounds, type Tie } from './force';
import { type Box, route } from './routes';

/** What the map draws: the root and what is around it, one chapter, or everything. */
export type MapMode = 'around' | 'chapter' | 'all';

/** The middle of the graph the camera moves (see work-map.css), where «Alrededor de» puts its root. */
const MIDDLE = { x: 720, y: 408 };
const STYLE_ORDER = { plain: 0, shaded: 1, dashed: 2 } as const;

/** The two rings of «Alrededor de» (PropMapa): people close to the root, places, objects and secrets further out. */
const NEAR_RING: readonly [number, number] = [215, 165];
const FAR_RING: readonly [number, number] = [300, 290];
/** Half the room a ring may take, so that it reads at the default zoom beside the lateral and the panel. */
const ROOM = { x: 400, y: 320 };
/** The most chips a ring tries before it says «N más». */
const NEAR_MOST = 8;
const FAR_MOST = 10;
/** The widest a place, object or secret is drawn: a longer name is cut and read whole in its title. */
export const FAR_WIDTH = 200;
/** The air kept between two chips. */
const GAP = 10;

/**
 * «Todo» and «Un capítulo» draw each type in its own block (people first); the cell each chip takes in its block. People
 * zigzag (every other column a little lower), so that a relation between two of them never runs through the one between.
 */
const CELLS = {
  all: { person: { columns: 4, width: 200, height: 100, zig: 48 }, other: { columns: 2, width: 204, height: 52, zig: 0 } },
  chapter: { person: { columns: 3, width: 240, height: 150, zig: 48 }, other: { columns: 3, width: 240, height: 96, zig: 0 } },
} as const;
const BLOCK_GAP = 40;
/** The least scale the map opens at, so that a 12 px name stays about 11 px: its roots are laid out no wider than the room holds at it. */
export const OPEN_SCALE = 0.85;
const FIRST_ROW = 120;

export interface PlacedNode {
  /** A person is drawn as a pill with initials; anything else (a place, a secret…) as a quieter, smaller one. */
  readonly person: boolean;
  readonly centre: boolean;
  readonly node: MapNode;
  readonly type: RootType | undefined;
  readonly x: number;
  readonly y: number;
  /** The block of its type in «Todo» and «Un capítulo» (0 is the first, the people); the ring in «Alrededor de». */
  readonly cluster: number;
  /** The name as the chip shows it: whole, or cut at a word after two lines with the whole in its title. */
  readonly display?: string;
  /** In «Un capítulo», what it knows, in short lines that never cut a word: «sabe: …», «y 2 más». */
  readonly caption?: readonly string[];
}

export interface PlacedEdge {
  readonly edge: MapEdge;
  readonly from: PlacedNode;
  readonly to: PlacedNode;
  /** Where its words sit. */
  readonly x: number;
  readonly y: number;
  readonly id: string;
  /** Its path, straight or bent around the roots in its way. */
  readonly d: string;
}

/** The roots a ring of «Alrededor de» has no room for, behind one «N más» chip that opens them in the panel. */
export interface MoreChip {
  readonly ring: 'near' | 'far';
  readonly x: number;
  readonly y: number;
  readonly roots: readonly RootSummary[];
}

export interface MapLayout {
  readonly nodes: PlacedNode[];
  readonly edges: PlacedEdge[];
  readonly more: MoreChip[];
}

interface Item {
  readonly node: MapNode;
  readonly type: RootType | undefined;
}


/** Which line a map edge is, so that a line stays chosen while the map is read again. */
export function edgeKey(edge: MapEdge): string {
  return [edge.from, edge.to, edge.kind, edge.label ?? ''].join('|');
}

/** A line that stands for a relation between two roots: a relationship root (firm or in draft) or a line the author labelled. */
export function isRelation(edge: MapEdge): boolean {
  return edge.kind === 'relationship' || edge.kind === 'labelled' || (edge.kind === 'draft' && edge.relationshipId !== null);
}

/**
 * The lines each view draws: «Alrededor de», only those that start or end at its root (never between the roots around it);
 * «Todo» and «Un capítulo», only relations. The lines the scenes suggest only when «Sugerencias» is on.
 */
function drawnEdge(edge: MapEdge, mode: MapMode, suggestions: boolean, centre: string | null): boolean {
  if (mode === 'around' && centre !== null) return (edge.from === centre || edge.to === centre) && (suggestions || edge.kind !== 'suggested');
  return edge.kind === 'suggested' ? suggestions : isRelation(edge);
}

/** How wide a chip is drawn, about, from its name: what the rings need to keep chips apart. */
function chipWidth(name: string, person: boolean): number {
  return person ? 46 + name.length * 6.6 : Math.min(FAR_WIDTH, 41 + name.length * 6.4);
}

function ring(count: number, [rx, ry]: readonly [number, number], start: number): [number, number][] {
  return Array.from({ length: count }, (_, at) => {
    const angle = start + (at / Math.max(1, count)) * Math.PI * 2;
    return [Math.round(MIDDLE.x + rx * Math.cos(angle)), Math.round(MIDDLE.y + ry * Math.sin(angle))];
  });
}

function overlaps(a: Box, b: Box): boolean {
  return Math.abs(a.x - b.x) * 2 < a.w + b.w + GAP && Math.abs(a.y - b.y) * 2 < a.h + b.h + GAP;
}

function legible(boxes: readonly Box[]): boolean {
  const inside = boxes.every((box) => Math.abs(box.x - MIDDLE.x) + box.w / 2 <= ROOM.x && Math.abs(box.y - MIDDLE.y) + box.h / 2 <= ROOM.y);
  return inside && boxes.every((box, at) => boxes.slice(at + 1).every((other) => !overlaps(box, other)));
}

/** How a ring is drawn: its two radii, the angle of its first place, and whether it holds people. */
interface RingShape {
  readonly size: readonly [number, number];
  readonly start: number;
  readonly person: boolean;
}

/** One ring with `count` places: the roots that fit, and a «N más» chip in the last place when some do not. */
function ringPlaces(items: readonly Item[], count: number, { size, start, person }: RingShape) {
  const shown = count < items.length ? items.slice(0, Math.max(0, count - 1)) : items.slice(0, count);
  const points = ring(count, size, start);
  const boxes: Box[] = points.map(([x, y], at) => {
    const item = shown[at];
    const name = item?.node.root.name ?? '';
    return { x, y, w: item ? chipWidth(name, person) : 72, h: person ? 30 : name.length > FAR_CHARS ? 42 : 26 };
  });
  return { shown, points, boxes, hidden: items.slice(shown.length) };
}

/** The most roots both rings hold without a chip touching another or leaving the room, people first. */
function fitRings(near: readonly Item[], far: readonly Item[], centreName: string) {
  const centre: Box = { x: MIDDLE.x, y: MIDDLE.y, w: chipWidth(centreName, true) + 30, h: 38 };
  const [nearMost, farMost] = [Math.min(near.length, NEAR_MOST), Math.min(far.length, FAR_MOST)];
  // Each ring that has roots keeps at least one place, for a root or for its «N más».
  const [nearLeast, farLeast] = [Math.min(1, near.length), Math.min(1, far.length)];
  for (let total = nearMost + farMost; total >= nearLeast + farLeast; total -= 1) {
    for (let nearCount = Math.min(nearMost, total - farLeast); nearCount >= Math.max(nearLeast, total - farMost); nearCount -= 1) {
      const farCount = total - nearCount;
      const inner = ringPlaces(near, nearCount, { size: NEAR_RING, start: -Math.PI / 2, person: true });
      const outer = ringPlaces(far, farCount, { size: FAR_RING, start: Math.PI / 2 - Math.PI / Math.max(1, farCount), person: false });
      if (legible([centre, ...inner.boxes, ...outer.boxes])) return { inner, outer };
    }
  }
  return { inner: ringPlaces(near, 0, { size: NEAR_RING, start: 0, person: true }), outer: ringPlaces(far, 0, { size: FAR_RING, start: 0, person: false }) };
}

/** The order the roots around take their places: those joined by a relation first, then the most named. */
function aroundOrder(edges: readonly MapEdge[], centre: string): (a: Item, b: Item) => number {
  const related = new Set(edges.filter(isRelation).flatMap((edge) => (edge.from === centre ? [edge.to] : edge.to === centre ? [edge.from] : [])));
  const rank = (item: Item): number => (related.has(item.node.root.id) ? 0 : 1);
  return (a, b) => rank(a) - rank(b) || b.node.mentions - a.node.mentions || a.node.root.name.localeCompare(b.node.root.name, 'es');
}

/** «Alrededor de» (PropMapa): the root in the middle, the people joined to it on a ring, everything else on a wider one. */
function aroundLayout(items: readonly Item[], edges: readonly MapEdge[], centre: Item): { nodes: PlacedNode[]; more: MoreChip[] } {
  const id = centre.node.root.id;
  const around = items.filter((item) => item.node.root.id !== id).sort(aroundOrder(edges, id));
  const { inner, outer } = fitRings(around.filter((item) => item.type?.relationMember), around.filter((item) => !item.type?.relationMember), centre.node.root.name);
  const placed = (ringItems: Item[], points: [number, number][], cluster: number): PlacedNode[] => ringItems.map((item, at) => ({
    ...item, x: points[at][0], y: points[at][1], cluster, person: Boolean(item.type?.relationMember), centre: false,
  }));
  const more = (ringOf: ReturnType<typeof ringPlaces>, kind: MoreChip['ring']): MoreChip[] => {
    const last = ringOf.points.at(-1);
    return ringOf.hidden.length && last ? [{ ring: kind, x: last[0], y: last[1], roots: ringOf.hidden.map((item) => item.node.root) }] : [];
  };
  return {
    nodes: [
      { ...centre, x: MIDDLE.x, y: MIDDLE.y, cluster: 0, person: Boolean(centre.type?.relationMember), centre: true },
      ...placed(inner.shown, inner.points, 0),
      ...placed(outer.shown, outer.points, 1),
    ],
    more: [...more(inner, 'near'), ...more(outer, 'far')],
  };
}

/** The cell a block's chips take; people joined by no relation are packed closer, with no zigzag (no line to keep clear). */
interface Cell {
  readonly columns: number;
  readonly width: number;
  readonly height: number;
  readonly zig: number;
}

/** The room a map has at its usual size, in the graph's pixels, when the window has not said yet. */
const DEFAULT_ROOM = { width: 800, height: 640 };
/** People with no relation between them, packed as a list of names. */
const PACKED = { gap: 12, height: 52 };

function cellOf(group: readonly Item[], chapter: boolean, related: ReadonlySet<string>): Cell {
  const cells = chapter ? CELLS.chapter : CELLS.all;
  const person = Boolean(group[0].type?.relationMember);
  // In «Un capítulo» a chip may carry a note under it; one with none takes no more room than in «Todo».
  const noted = chapter && group.some((item) => item.node.facts.length > 0);
  if (!person) return chapter && !noted ? { ...cells.other, height: CELLS.all.other.height } : cells.other;
  if (group.some((item) => related.has(item.node.root.id))) return cells.person;
  if (chapter) return noted ? { ...cells.person, height: 112, zig: 0 } : { ...cells.person, height: CELLS.all.other.height, zig: 0 };
  const widest = Math.max(...group.map((item) => chipWidth(item.node.root.name, true)));
  return { columns: 2, width: Math.round(widest + PACKED.gap), height: PACKED.height, zig: 0 };
}

/** A block of one type's roots: its cell, how many to a row and the room it takes. */
interface Block {
  readonly group: readonly Item[];
  readonly cell: Cell;
  readonly cluster: number;
  readonly perRow: number;
  readonly width: number;
  readonly height: number;
}

function blockHeight(count: number, cell: Cell, columns: number): number {
  return Math.ceil(count / columns) * cell.height + (Math.min(columns, count) > 1 ? cell.zig : 0);
}

/**
 * How many columns the first block (the people) takes: its usual number, or more when the whole map is taller than the
 * room and the room is wide enough, so that a map that can be read whole opens whole.
 */
function firstColumns(groups: readonly { items: readonly Item[]; cell: Cell }[], room: { width: number; height: number }): number {
  const [first, ...rest] = groups;
  const others = rest.reduce((sum, group) => sum + blockHeight(group.items.length, group.cell, group.cell.columns) + BLOCK_GAP, 0);
  let columns = first.cell.columns;
  while (others + blockHeight(first.items.length, first.cell, columns) > room.height && (columns + 1) * first.cell.width <= room.width && columns < first.items.length) {
    columns += 1;
  }
  return columns;
}

/** «Todo» and «Un capítulo»: one block per type in the kit's order, one under another, people first. */
function blockLayout(items: readonly Item[], types: readonly RootType[], how: { chapter: boolean; related: ReadonlySet<string>; room?: { width: number; height: number }; top?: number }): PlacedNode[] {
  const order = [...types].sort((a, b) => Number(b.relationMember) - Number(a.relationMember));
  const known = new Set(types.map((kind) => kind.id));
  const groups = [...order.map((kind) => items.filter((item) => item.node.root.typeId === kind.id)), items.filter((item) => !known.has(item.node.root.typeId))]
    .filter((group) => group.length)
    .map((group) => ({ items: group, cell: cellOf(group, how.chapter, how.related) }));
  if (!groups.length) return [];
  const widest = firstColumns(groups, how.room ?? DEFAULT_ROOM);
  const sized = groups.map(({ items: group, cell }, cluster) => {
    const perRow = cluster === 0 ? widest : cell.columns;
    return { group, cell, cluster, perRow, width: Math.min(perRow, group.length) * cell.width, height: blockHeight(group.length, cell, perRow) };
  });
  // The blocks lie side by side, in rows as wide as the room allows, so that the map is wide, not a long column.
  const limit = Math.max((how.room ?? DEFAULT_ROOM).width, ...sized.map((block) => block.width));
  let [top, left, tall] = [how.top ?? FIRST_ROW, 0, 0];
  const rows: { blocks: Block[]; width: number; top: number }[] = [];
  for (const block of sized) {
    if (rows.length && left + block.width <= limit) rows[rows.length - 1].blocks.push(block);
    else {
      top += tall && rows.length ? tall + BLOCK_GAP : 0;
      [left, tall] = [0, 0];
      rows.push({ blocks: [block], width: 0, top });
    }
    left += block.width + BLOCK_GAP;
    tall = Math.max(tall, block.height);
    rows[rows.length - 1].width = left - BLOCK_GAP;
  }
  return rows.flatMap((row) => placeRow(row));
}

/** One row of blocks, centred on the middle: each block's roots in its cells. */
function placeRow(row: { blocks: readonly Block[]; width: number; top: number }): PlacedNode[] {
  const nodes: PlacedNode[] = [];
  let at = MIDDLE.x - row.width / 2;
  for (const { group, cell, cluster, perRow, width } of row.blocks) {
    const person = Boolean(group[0].type?.relationMember);
    group.forEach((item, index) => {
      const [column, line] = [index % perRow, Math.floor(index / perRow)];
      const inRow = Math.min(perRow, group.length - line * perRow);
      nodes.push({ ...item, cluster, person, centre: false, x: Math.round(at + width / 2 + (column - (inRow - 1) / 2) * cell.width), y: row.top + line * cell.height + (column % 2) * cell.zig });
    });
    at += width + BLOCK_GAP;
  }
  return nodes;
}

/** What a root takes on the map before it is placed: its chip and, in «Un capítulo», the note that hangs under it. */
function bodyOf(item: Item, withNote: boolean): Body {
  const name = item.node.root.name;
  const person = Boolean(item.type?.relationMember);
  const chip = person ? { w: chipWidth(name, true), h: 30 } : { w: Math.min(FAR_WIDTH, chipWidth(name, false)), h: twoLines(name, FAR_CHARS).join(' ').length > FAR_CHARS ? 42 : 26 };
  const lines = withNote ? captionOf(item.node.facts) : [];
  const note = lines.length ? { w: Math.min(CAPTION_WIDTH, 16 + Math.max(...lines.map((line) => line.length)) * 6.6), h: lines.length * 16 + 8 } : { w: 0, h: 0 };
  return { id: item.node.root.id, chip, note, w: Math.max(chip.w, note.w), h: chip.h + (note.h ? 4 + note.h : 0), x: 0, y: 0 };
}

/** About how wide a letter of the words on a line is. */
const LABEL_CHAR = 6;

function labelWidth({ label }: MapEdge): number {
  return label ? label.length * LABEL_CHAR : 0;
}

interface Shown {
  readonly ids: ReadonlySet<string>;
  readonly enabled: (typeId: string) => boolean;
}

/** Whether a line joins two different roots of the ones shown, and its own type is shown too. */
function joinsShown(edge: MapEdge, { ids, enabled }: Shown): boolean {
  return ids.has(edge.from) && ids.has(edge.to) && edge.from !== edge.to && (!edge.typeId || enabled(edge.typeId));
}

/** The ties between the roots drawn: every line the kit has between two of them, drawn in this view or not (the ones not drawn still pull). */
function tiesAmong(view: MapView, shown: Shown, drawn: ReadonlySet<string>): Tie[] {
  const pairs = new Map<string, Tie>();
  for (const edge of view.edges.filter((one) => joinsShown(one, shown))) {
    const [a, b] = edge.from < edge.to ? [edge.from, edge.to] : [edge.to, edge.from];
    const key = `${a}|${b}`;
    const lined = drawn.has(key);
    if (edge.kind !== 'suggested' || lined) pairs.set(key, { a, b, drawn: lined, label: Math.max(pairs.get(key)?.label ?? 0, labelWidth(edge)) });
  }
  return [...pairs.values()];
}

/**
 * «Todo» and «Un capítulo»: the roots with a tie to another are placed by their ties (a place or an object stands near the
 * characters it is joined to, and the lines cross as little as can be), the rest in blocks of their type under them.
 */
function tiedLayout(items: readonly Item[], view: MapView, how: { chapter: boolean; ties: readonly Tie[]; related: ReadonlySet<string>; room?: { width: number; height: number }; withNote: boolean }): PlacedNode[] {
  const tied = new Set(how.ties.flatMap((tie) => [tie.a, tie.b]));
  const joined = items.filter((item) => tied.has(item.node.root.id));
  const bodies = joined.map((item) => bodyOf(item, how.withNote));
  const left = new Set(arrange(bodies, how.ties, how.room ?? DEFAULT_ROOM, how.chapter));
  const placed = bodies.filter((body) => !left.has(body.id));
  const box = bounds(placed);
  const [shiftX, shiftY] = [MIDDLE.x, FIRST_ROW - 15 - box.top];
  const nodes: PlacedNode[] = joined.flatMap((item, at) => {
    const body = bodies[at];
    const person = Boolean(item.type?.relationMember);
    return left.has(body.id) ? [] : [{ ...item, person, centre: false, cluster: person ? 0 : 1, x: Math.round(body.x + shiftX), y: Math.round(body.y + shiftY - body.h / 2 + body.chip.h / 2) }];
  });
  const alone = items.filter((item) => !tied.has(item.node.root.id) || left.has(item.node.root.id));
  const top = placed.length ? box.bottom + shiftY + BLOCK_GAP + 15 : FIRST_ROW;
  return [...nodes, ...blockLayout(alone, view.types, { chapter: how.chapter, related: how.related, room: how.room, top })];
}

/** Whether a type is drawn: as the author's chip says; until she presses it, a chapter draws all it names and the other views leave out the kit's hidden ones. */
export function typeShown(kind: Pick<RootType, 'id' | 'mapHidden'>, filters: ReadonlyMap<string, boolean>, chapter: boolean): boolean {
  return filters.get(kind.id) ?? (chapter || !kind.mapHidden);
}

/** The roots each view draws: in «Alrededor de», the root and those its lines reach; elsewhere, every root of the enabled types. */
function shownItems(view: MapView, filters: ReadonlyMap<string, boolean>): { items: Item[]; enabled: (typeId: string) => boolean } {
  const types = new Map(view.types.map((kind) => [kind.id, kind]));
  const enabled = (typeId: string): boolean => typeShown(types.get(typeId) ?? { id: typeId, mapHidden: false }, filters, view.groupId !== null);
  const items = view.nodes.filter(({ root }) => enabled(root.typeId)).map((node) => ({
    node: { ...node, facts: node.facts.filter((fact) => enabled(fact.typeId)) },
    type: types.get(node.root.typeId),
  }));
  // By style, then by name, so that the same roots give the same map whatever order the engine lists them in.
  const names = new Intl.Collator('es', { sensitivity: 'base' });
  items.sort((a, b) => STYLE_ORDER[a.type?.mapStyle ?? 'plain'] - STYLE_ORDER[b.type?.mapStyle ?? 'plain'] || names.compare(a.node.root.name, b.node.root.name) || (a.node.root.id < b.node.root.id ? -1 : 1));
  return { items, enabled };
}

/** What a map draws: its view, whether the scenes' suggestions are on, and the root «Alrededor de» is around. */
export interface MapDrawing {
  readonly mode: MapMode;
  readonly suggestions: boolean;
  readonly centre: string | null;
  /** The room the map has at its usual size, in the graph's pixels: «Todo» packs its people to fit it when it can. */
  readonly room?: { readonly width: number; readonly height: number };
  /** The nodes the author put in place, by root: «Todo» and «Un capítulo» draw them there; «Alrededor de» keeps its rings. */
  readonly pins?: ReadonlyMap<string, { readonly x: number; readonly y: number }>;
}

export function mapLayout(view: MapView, filters: ReadonlyMap<string, boolean>, { mode, suggestions, centre, room, pins }: MapDrawing): MapLayout {
  const { items, enabled } = shownItems(view, filters);
  const ids = new Set(items.map((item) => item.node.root.id));
  const lines = view.edges.filter((edge) => drawnEdge(edge, mode, suggestions, centre) && ids.has(edge.from) && ids.has(edge.to) && (!edge.typeId || enabled(edge.typeId)));
  const middle = mode === 'around' ? items.find((item) => item.node.root.id === centre) : undefined;
  let placed: { nodes: PlacedNode[]; more: MoreChip[] };
  if (middle) {
    const reached = new Set(lines.flatMap((edge) => [edge.from, edge.to]));
    placed = aroundLayout(items.filter((item) => item.node.root.id === centre || reached.has(item.node.root.id)), lines, middle);
  } else {
    const related = new Set(lines.filter(isRelation).flatMap((edge) => [edge.from, edge.to]));
    const drawn = new Set(lines.filter((edge) => edge.kind !== 'link').map((edge) => (edge.from < edge.to ? `${edge.from}|${edge.to}` : `${edge.to}|${edge.from}`)));
    const ties = tiesAmong(view, { ids, enabled }, drawn);
    placed = { nodes: tiedLayout(items, view, { chapter: mode === 'chapter', ties, related, room, withNote: mode === 'chapter' && view.groupId !== null }), more: [] };
  }
  const captions = mode === 'chapter' && view.groupId !== null;
  placed.nodes = placed.nodes.map((node) => ({
    ...node,
    ...(mode === 'around' ? {} : pins?.get(node.node.root.id)),
    display: node.person ? node.node.root.name : twoLines(node.node.root.name, FAR_CHARS).join(' '),
    caption: captions ? captionOf(node.node.facts) : [],
  }));
  const byId = new Map(placed.nodes.map((node) => [node.node.root.id, node]));
  const edges = lines.flatMap((edge, index) => {
    const [from, to] = [byId.get(edge.from), byId.get(edge.to)];
    return from && to ? [{ edge, from, to, id: `map-edge-${index}` }] : [];
  });
  return { nodes: placed.nodes, edges: routeEdges(edges, placed.nodes), more: placed.more };
}

/** Each line's route, bent around every chip and note but its own two chips; two words on one pair do not overlap. */
function routeEdges(edges: Omit<PlacedEdge, 'x' | 'y' | 'd'>[], nodes: readonly PlacedNode[]): PlacedEdge[] {
  const labels = new Map<string, number>();
  return edges.map((placed) => {
    const { edge, from, to } = placed;
    const others = nodes.flatMap((node) => boxesOf(node, node === from || node === to));
    const way = route(from, to, others, { from: { x: from.x, y: from.y, ...chipSize(from) }, to: { x: to.x, y: to.y, ...chipSize(to) } });
    const pair = JSON.stringify([edge.from, edge.to]);
    const offset = labels.get(pair) ?? 0;
    if (edge.label || edge.kind === 'suggested') labels.set(pair, offset + 1);
    return { ...placed, d: way.d, x: way.x, y: way.y + offset * 16 };
  });
}

/** How wide a chip is drawn and how tall, with its name on one line or two. */
function chipSize(node: PlacedNode): { w: number; h: number } {
  if (node.centre) return { w: chipWidth(node.node.root.name, true) + 30, h: 38 };
  if (node.person) return { w: chipWidth(node.node.root.name, true), h: 30 };
  const lines = (node.display ?? node.node.root.name).length > FAR_CHARS ? 2 : 1;
  return { w: Math.min(FAR_WIDTH, chipWidth(node.node.root.name, false)), h: lines === 2 ? 42 : 26 };
}

/**
 * The boxes a line must keep clear of a node: its chip and its note. At the two ends of a line only the note counts: the
 * line starts at the chip's edge and goes around the note that hangs under it, never from under it (fix pass T12).
 */
function boxesOf(node: PlacedNode, end: boolean): Box[] {
  const chip = chipSize(node);
  const boxes: Box[] = end ? [] : [{ x: node.x, y: node.y, ...chip }];
  const caption = node.caption ?? [];
  if (caption.length) {
    const width = Math.min(CAPTION_WIDTH, 16 + Math.max(...caption.map((line) => line.length)) * 6.6);
    const height = caption.length * 16 + 8;
    boxes.push({ x: node.x, y: node.y + chip.h / 2 + 4 + height / 2, w: width, h: height });
  }
  return boxes;
}

/** The most characters a line of a «sabe» note holds, and of a place's or a secret's chip. */
const CAPTION_CHARS = 32;
const CAPTION_WIDTH = 210;
const FAR_CHARS = 26;

/** Words in lines of at most `width` characters, never cutting one. */
function wrap(text: string, width: number): string[] {
  const lines: string[] = [];
  for (const word of text.split(/\s+/u).filter(Boolean)) {
    const last = lines.at(-1);
    if (last !== undefined && last.length + 1 + word.length <= width) lines[lines.length - 1] = `${last} ${word}`;
    else lines.push(word);
  }
  return lines;
}

/** Words in at most two lines: what does not fit is cut after the last whole word, with «…». */
export function twoLines(text: string, width: number): string[] {
  const lines = wrap(text, width);
  if (lines.length <= 2) return lines;
  const second = wrap(lines.slice(1).join(' '), width - 2)[0] ?? '';
  return [lines[0], `${second}…`];
}

/** One fact, as a note says it: «sabe: Las cartas». */
export function factText(fact: MapFact): string {
  const said = fact.suspects ? (fact.state === 'draft' ? 'suspectedDraft' : 'suspected') : fact.state;
  return fill(es.maps[said], { root: fact.name });
}

/** The order a note says what a root knows: what it knows, what it has seen in a draft, what it suspects, what it does not know. */
const FACT_ORDER = { known: 0, draft: 1, suspected: 2, unknown: 3 } as const;

const standing = (fact: MapFact): keyof typeof FACT_ORDER => (fact.suspects ? 'suspected' : fact.state);

/**
 * What a root knows at the end of the chapter, in at most two lines that never cut a word, and the rest counted by state:
 * «sabe: …», «y 3 más, 2 que no sabe». A note never counts what a root does not know as more it knows (fix pass T4).
 */
export function captionOf(facts: readonly MapFact[]): string[] {
  const ordered = [...facts].sort((a, b) => FACT_ORDER[standing(a)] - FACT_ORDER[standing(b)]);
  const lines: string[] = [];
  let shown = 0;
  for (const fact of ordered) {
    const wrapped = wrap(factText(fact), CAPTION_CHARS);
    if (lines.length + wrapped.length > 2) break;
    lines.push(...wrapped);
    shown += 1;
  }
  if (!shown && ordered.length) {
    lines.push(...twoLines(factText(ordered[0]), CAPTION_CHARS));
    shown = 1;
  }
  const rest = restOf(ordered.slice(shown));
  return rest ? [...lines, ...wrap(rest, CAPTION_CHARS)] : lines;
}

/** The facts a note has no room for, counted by state: «y 3 más, 1 en borrador, 2 que no sabe». */
function restOf(facts: readonly MapFact[]): string {
  const parts = (['known', 'draft', 'suspected', 'unknown'] as const).flatMap((state) => {
    const count = facts.filter((fact) => standing(fact) === state).length;
    return count ? [fill(es.maps.factsMore[state], { count: String(count) })] : [];
  });
  return parts.length ? fill(es.maps.knowsMore, { rest: parts.join(', ') }) : '';
}

/** What a root is joined to, counted by type: «7 relaciones · 5 secretos». */
/**
 * The roots «Alrededor de» draws around a root (those on its rings and those behind «N más»): the panel's «Conexiones» and the
 * panel's footer count these, so they always agree with the drawing.
 */
export function aroundRoots(view: MapView, filters: ReadonlyMap<string, boolean>, suggestions: boolean, id: string): RootSummary[] {
  const { items, enabled } = shownItems(view, filters);
  const shown = new Map(items.map((item) => [item.node.root.id, item.node.root]));
  const found = new Map<string, RootSummary>();
  for (const edge of view.edges) {
    if (!drawnEdge(edge, 'around', suggestions, id) || (edge.typeId && !enabled(edge.typeId))) continue;
    const other = shown.get(edge.from === id ? edge.to : edge.from);
    if (other && other.id !== id && shown.has(id)) found.set(other.id, other);
  }
  return [...found.values()];
}

/** The lines «Alrededor de» draws at a root, whichever view is open: the one list its card gives. */
export function linesOf(view: MapView, filters: ReadonlyMap<string, boolean>, suggestions: boolean, id: string): MapEdge[] {
  const { items, enabled } = shownItems(view, filters);
  const shown = new Set(items.map((item) => item.node.root.id));
  return view.edges.filter((edge) => drawnEdge(edge, 'around', suggestions, id) && shown.has(edge.from) && shown.has(edge.to) && (!edge.typeId || enabled(edge.typeId)));
}

/**
 * The lines of the root the author points at that the view does not draw («Todo» and «Un capítulo» draw relations only): its
 * links to places, objects and secrets, as «Alrededor de» draws them, laid over the map while its card is open.
 */
export function focusEdges(layout: MapLayout, lines: readonly MapEdge[]): PlacedEdge[] {
  const drawn = new Set(layout.edges.map(({ edge }) => edgeKey(edge)));
  const nodes = new Map(layout.nodes.map((node) => [node.node.root.id, node]));
  const fresh = lines.filter((edge) => !drawn.has(edgeKey(edge))).flatMap((edge, index) => {
    const [from, to] = [nodes.get(edge.from), nodes.get(edge.to)];
    return from && to ? [{ edge, from, to, id: `map-focus-${index}` }] : [];
  });
  return routeEdges(fresh, layout.nodes);
}

/** The map with only one root and the roots a line joins it to. */
export function neighbours(view: MapView, id: string): MapView {
  const keep = new Set([id]);
  for (const { from, to } of view.edges) {
    if (from === id) keep.add(to);
    if (to === id) keep.add(from);
  }
  return {
    ...view,
    nodes: view.nodes.filter(({ root }) => keep.has(root.id)),
    edges: view.edges.filter(({ from, to }) => keep.has(from) && keep.has(to)),
  };
}
