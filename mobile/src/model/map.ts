// The map as the phone and the tablet draw it (P12): the desktop's own layout rules choose who is drawn, who stands near whom and
// which lines show; this file only puts them on a touch screen, and names what is chosen.
import type { MapEdge, MapView, RootSummary, RootType } from '@engine/bindings';
import { edgeKey, mapLayout, type MapMode, type PlacedEdge, type PlacedNode } from '@ui/features/maps/layout';
import { initials } from '@ui/rules/connections';
import { es, fill } from '@ui/copy/es';

export type { MapMode } from '@ui/features/maps/layout';

/** The room the around view draws in, in points: the board's (393 wide, 560 tall). */
export const AROUND_ROOM = { width: 393, height: 560 } as const;

export interface DrawnNode {
  readonly id: string;
  readonly name: string;
  readonly initials: string;
  readonly kind: 'centre' | 'person' | 'place';
  readonly typeLabel: string;
  readonly x: number;
  readonly y: number;
  /** The width of a pill, or the diameter of a circle. */
  readonly w: number;
  readonly h: number;
  readonly dashed: boolean;
  /** Which of the four thread tones a person takes. */
  readonly tone: 0 | 1 | 2 | 3;
  readonly mentions: number;
  /** Whether the name hangs above the circle: it never sits on the line that comes from the middle. */
  readonly nameAbove: boolean;
}

export interface DrawnEdge {
  readonly key: string;
  readonly from: string;
  readonly to: string;
  readonly kind: MapEdge['kind'];
  readonly relation: boolean;
  readonly d: string;
  readonly label: string | null;
  readonly labelAt: { readonly x: number; readonly y: number };
  readonly relationshipId: string | null;
}

export interface MoreMark {
  readonly ring: 'near' | 'far';
  readonly x: number;
  readonly y: number;
  readonly label: string;
  readonly roots: readonly RootSummary[];
}

export interface PhoneMap {
  readonly mode: MapMode;
  readonly nodes: readonly DrawnNode[];
  readonly edges: readonly DrawnEdge[];
  readonly more: readonly MoreMark[];
  readonly bounds: { readonly left: number; readonly top: number; readonly right: number; readonly bottom: number };
  /** The root «Alrededor de» is around, when it is. */
  readonly centre: string | null;
}

export interface MapChoices {
  readonly mode: MapMode;
  readonly centre: string | null;
  readonly suggestions: boolean;
  /** The types the author hid or showed; a type with no choice follows its kit. */
  readonly filters: ReadonlyMap<string, boolean>;
}

const TONES = [0, 1, 2, 3] as const;
const TAU = Math.PI * 2;

/** Which tone a person takes: by their place among the people of the map, so the same person is always the same colour. */
export function toneOf(view: MapView, rootId: string): 0 | 1 | 2 | 3 {
  const people = view.nodes.filter((node) => view.types.find((type) => type.id === node.root.typeId)?.relationMember).map((node) => node.root.id).sort();
  const at = people.indexOf(rootId);
  return TONES[(at < 0 ? 0 : at) % TONES.length] ?? 0;
}

/** How wide a pill is: its words at 12 points and the room around them. */
export function pillWidth(name: string): number {
  return Math.min(180, Math.round(28 + name.length * 6.4));
}

function typeOf(view: MapView, id: string): RootType | undefined {
  return view.types.find((type) => type.id === id);
}

/** The first people of the ring, then the places, on the circles the board draws (PropMapa): 107 and about 165 points from the root. */
function aroundPoints(count: number, radius: number, start: number, centre: { x: number; y: number }, squash = 1): { x: number; y: number }[] {
  return Array.from({ length: count }, (_, at) => {
    const angle = start + (at / Math.max(1, count)) * TAU;
    return { x: centre.x + radius * Math.cos(angle), y: centre.y + radius * squash * Math.sin(angle) };
  });
}

function straight(from: { x: number; y: number }, to: { x: number; y: number }): string {
  return `M ${from.x} ${from.y} L ${to.x} ${to.y}`;
}

function edgeOf(placed: PlacedEdge, d: string, at: { x: number; y: number }, view: MapView): DrawnEdge {
  const edge = placed.edge;
  return {
    key: edgeKey(edge),
    from: edge.from,
    to: edge.to,
    kind: edge.kind,
    relation: edge.kind === 'relationship' || edge.kind === 'labelled' || (edge.kind === 'draft' && edge.relationshipId !== null),
    d,
    label: edge.kind === 'suggested' ? fill(edge.count === 1 ? es.maps.scenesOne : es.maps.scenesMany, { count: String(edge.count ?? 0) }) : edge.label,
    labelAt: at,
    relationshipId: view.edges.find((item) => edgeKey(item) === edgeKey(edge))?.relationshipId ?? null,
  };
}

function nodeOf(placed: PlacedNode, view: MapView, at: { x: number; y: number }, kind: DrawnNode['kind']): DrawnNode {
  const root = placed.node.root;
  const circle = kind === 'centre' ? 64 : 44;
  return {
    id: root.id,
    name: root.name,
    initials: initials(root.name),
    kind,
    typeLabel: placed.type?.label ?? root.typeId,
    x: at.x,
    y: at.y,
    w: kind === 'place' ? pillWidth(root.name) : circle,
    h: kind === 'place' ? 26 : circle,
    dashed: placed.type?.mapStyle === 'dashed',
    tone: toneOf(view, root.id),
    mentions: placed.node.mentions,
    nameAbove: false,
  };
}

function boundsOf(nodes: readonly DrawnNode[]): PhoneMap['bounds'] {
  if (!nodes.length) return { left: 0, top: 0, right: AROUND_ROOM.width, bottom: AROUND_ROOM.height };
  // A person's name hangs under the circle: 22 points more below it.
  return {
    left: Math.min(...nodes.map((node) => node.x - node.w / 2)),
    top: Math.min(...nodes.map((node) => node.y - node.h / 2)),
    right: Math.max(...nodes.map((node) => node.x + node.w / 2)),
    bottom: Math.max(...nodes.map((node) => node.y + node.h / 2 + (node.kind === 'place' || node.nameAbove ? 0 : 24))),
  };
}

/**
 * What the map draws. «Alrededor de» stands the root in the middle, the people joined to it on a circle round it and the rest on a
 * wider one, as the board draws it; «Un capítulo» and «Todo» keep the desktop's own places, which the camera then fits.
 */
export function phoneMap(view: MapView, choices: MapChoices, room: { width: number; height: number } = AROUND_ROOM): PhoneMap {
  const layout = mapLayout(view, choices.filters, { mode: choices.mode, suggestions: choices.suggestions, centre: choices.centre, room: { width: 800, height: 640 } });
  if (choices.mode === 'around' && choices.centre) {
    const middle = { x: room.width / 2, y: room.height / 2 - 34 };
    const near = layout.nodes.filter((node) => !node.centre && node.person && node.cluster === 0);
    const far = layout.nodes.filter((node) => !node.centre && !(node.person && node.cluster === 0));
    const radius = Math.max(107, (near.length * 58) / TAU);
    const outer = Math.max(165, (far.length * 74) / TAU);
    const nearAt = aroundPoints(near.length, radius, -Math.PI / 2, middle);
    // The far circle starts half a step after the near one, so a place never stands behind a person's name.
    const farStart = -Math.PI / 2 + (near.length ? Math.PI / near.length : Math.PI / 3);
    const farAt = aroundPoints(far.length + layout.more.filter((chip) => chip.ring === 'far').length, outer, farStart, middle, 1.1);
    const at = new Map<string, { x: number; y: number }>();
    near.forEach((node, index) => at.set(node.node.root.id, nearAt[index] ?? middle));
    far.forEach((node, index) => at.set(node.node.root.id, farAt[index] ?? middle));
    const centre = layout.nodes.find((node) => node.centre);
    at.set(centre?.node.root.id ?? '', middle);
    const nodes = layout.nodes.map((node) => {
      const point = at.get(node.node.root.id) ?? middle;
      return { ...nodeOf(node, view, point, node.centre ? 'centre' : node.person ? 'person' : 'place'), nameAbove: !node.centre && point.y < middle.y - 20 };
    });
    const more = layout.more.map<MoreMark>((chip, index) => {
      const point = chip.ring === 'far' ? (farAt[far.length] ?? middle) : (nearAt[near.length - 1 - index] ?? middle);
      return { ring: chip.ring, x: point.x, y: point.y, label: fill(es.maps.more, { count: String(chip.roots.length) }), roots: chip.roots };
    });
    const edges = layout.edges.map((placed) => {
      const [from, to] = [at.get(placed.edge.from) ?? middle, at.get(placed.edge.to) ?? middle];
      return edgeOf(placed, straight(from, to), { x: (from.x + to.x) / 2, y: (from.y + to.y) / 2 }, view);
    });
    return { mode: 'around', nodes, edges, more, bounds: boundsOf(nodes), centre: choices.centre };
  }
  const nodes = layout.nodes.map((node) => nodeOf(node, view, { x: node.x, y: node.y }, node.person ? 'person' : 'place'));
  const edges = layout.edges.map((placed) => edgeOf(placed, placed.d, { x: placed.x, y: placed.y }, view));
  return { mode: choices.mode, nodes, edges, more: [], bounds: boundsOf(nodes), centre: null };
}

/** The camera that puts everything drawn in the room: where it moves and how much it scales, never past what a thumb can read. */
export function fitCamera(bounds: PhoneMap['bounds'], room: { width: number; height: number }, margin = 24): { x: number; y: number; scale: number } {
  const width = Math.max(1, bounds.right - bounds.left);
  const height = Math.max(1, bounds.bottom - bounds.top);
  const scale = Math.min(1, (room.width - 2 * margin) / width, (room.height - 2 * margin) / height);
  const fitted = Math.max(0.5, scale);
  return {
    scale: fitted,
    x: room.width / 2 - ((bounds.left + bounds.right) / 2) * fitted,
    y: room.height / 2 - ((bounds.top + bounds.bottom) / 2) * fitted,
  };
}

/** The camera after a pinch or a drag, kept between what a thumb can read and what still holds a whole map. */
export function clampScale(scale: number): number {
  return Math.min(2.5, Math.max(0.3, scale));
}

/** Where a screen point is in the map's own points, under a camera. */
export function toMap(camera: { x: number; y: number; scale: number }, point: { x: number; y: number }): { x: number; y: number } {
  return { x: (point.x - camera.x) / camera.scale, y: (point.y - camera.y) / camera.scale };
}

/** A camera that scales around a point of the screen: the map point under it stays under it. */
export function zoomAt(camera: { x: number; y: number; scale: number }, scale: number, at: { x: number; y: number }): { x: number; y: number; scale: number } {
  const next = clampScale(scale);
  const under = toMap(camera, at);
  return { scale: next, x: at.x - under.x * next, y: at.y - under.y * next };
}

/** The roots the map can be drawn around: the people first, in the order the kit lists them. */
export function centres(view: MapView): RootSummary[] {
  const person = (root: RootSummary): number => (typeOf(view, root.typeId)?.relationMember ? 0 : 1);
  return view.nodes.map((node) => node.root).sort((a, b) => person(a) - person(b));
}

/** Which root the map opens around when none is asked for: the first person the work has. */
export function firstCentre(view: MapView): string | null {
  return centres(view)[0]?.id ?? null;
}

/** The types the filter lists, and whether each one is drawn. */
export function typeChoices(view: MapView, filters: ReadonlyMap<string, boolean>): { id: string; label: string; on: boolean }[] {
  return view.types
    .filter((type) => !type.relation)
    .map((type) => ({ id: type.id, label: type.plural, on: filters.get(type.id) ?? !type.mapHidden }));
}

/** «amigos · 6 escenas juntas»: what a line says in the sheet under the map. */
export function edgeSummary(label: string | null, scenes: number | null): string {
  const together = scenes === null ? null : fill(scenes === 1 ? es.maps.scenesOne : es.maps.scenesMany, { count: String(scenes) });
  return [label, together && `${together} juntas`].filter(Boolean).join(' · ');
}
