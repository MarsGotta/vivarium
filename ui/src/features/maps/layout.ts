import type { MapEdge, MapNode, MapView, RootType } from '../../engine/bindings';

const GENERAL = [[640, 420], [900, 360], [520, 600], [420, 330], [820, 600], [1060, 500], [700, 220]];
const GROUP = [[600, 400], [880, 400], [560, 640], [480, 200], [1000, 220]];
const STYLE_ORDER = { plain: 0, shaded: 1, dashed: 2 } as const;

export interface PlacedNode {
  readonly node: MapNode;
  readonly type: RootType | undefined;
  readonly x: number;
  readonly y: number;
}

export interface PlacedEdge {
  readonly edge: MapEdge;
  readonly from: PlacedNode;
  readonly to: PlacedNode;
  readonly x: number;
  readonly y: number;
  readonly id: string;
}

export interface MapLayout {
  readonly nodes: PlacedNode[];
  readonly edges: PlacedEdge[];
}

function position(index: number, total: number, grouped: boolean): number[] {
  const anchors = grouped ? GROUP : GENERAL;
  if (total === 1) return [720, 408];
  if (total <= anchors.length) return anchors[index];
  const columns = Math.ceil(Math.sqrt(total * 1.25));
  return [720 + (index % columns - (columns - 1) / 2) * 260, 260 + Math.floor(index / columns) * 180];
}

/** Which line a map edge is, so that a line stays chosen while the map is read again. */
export function edgeKey(edge: MapEdge): string {
  return [edge.from, edge.to, edge.kind, edge.label ?? ''].join('|');
}

export function mapLayout(view: MapView, filters: ReadonlyMap<string, boolean>, suggestions = true): MapLayout {
  const types = new Map(view.types.map((kind) => [kind.id, kind]));
  const enabled = (typeId: string): boolean => view.groupId !== null || (filters.get(typeId) ?? !types.get(typeId)?.mapHidden);
  const items = view.nodes.filter(({ root }) => enabled(root.typeId)).map((node) => ({
    node: { ...node, facts: node.facts.filter((fact) => enabled(fact.typeId)) },
    type: types.get(node.root.typeId),
  }));
  items.sort((a, b) => STYLE_ORDER[a.type?.mapStyle ?? 'plain'] - STYLE_ORDER[b.type?.mapStyle ?? 'plain']);
  const nodes = items.map((item, index) => {
    const [x, y] = position(index, items.length, view.groupId !== null);
    return { ...item, x, y };
  });
  const byId = new Map(nodes.map((node) => [node.node.root.id, node]));
  const edges = view.edges.filter((edge) => suggestions || edge.kind !== 'suggested').flatMap((edge, index) => {
    const from = byId.get(edge.from);
    const to = byId.get(edge.to);
    return from && to && (!edge.typeId || enabled(edge.typeId))
      ? [{ edge, from, to, id: `map-edge-${index}` }]
      : [];
  });
  return {
    nodes,
    edges: placeLabels(edges),
  };
}

function placeLabels(edges: Omit<PlacedEdge, 'x' | 'y'>[]): PlacedEdge[] {
  const labels = new Map<string, number>();
  return edges.map((placed) => {
    const { edge, from, to } = placed;
    const pair = JSON.stringify([edge.from, edge.to]);
    const offset = labels.get(pair) ?? 0;
    if (edge.label || edge.kind === 'suggested') labels.set(pair, offset + 1);
    return { ...placed, x: (from.x + to.x) / 2, y: (from.y + to.y) / 2 + offset * 16 };
  });
}

export function rootConnections(root: PlacedNode, layout: MapLayout, types: RootType[]): string {
  const id = root.node.root.id;
  const sets = new Map<string, Set<string>>();
  const count = (typeId: string, rootId: string): void => {
    const matches = sets.get(typeId) ?? new Set<string>();
    matches.add(rootId);
    sets.set(typeId, matches);
  };
  for (const { edge } of layout.edges) {
    if (edge.relationshipId && edge.typeId && (edge.from === id || edge.to === id)) count(edge.typeId, edge.relationshipId);
  }
  for (const fact of root.node.facts) count(fact.typeId, fact.rootId);
  return types.flatMap((type) => {
    const total = sets.get(type.id)?.size;
    return total ? [`${total} ${(total === 1 ? type.label : type.plural).toLocaleLowerCase('es')}`] : [];
  }).join(' · ');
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
