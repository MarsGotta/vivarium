// What the map says of a root: beside its drawing, in its card in the panel and in the sentence under it.
import { es, fill } from '../../copy/es';
import type { MapView, RootSummary, RootType } from '../../engine/bindings';
import { aroundRoots, edgeKey, isRelation, linesOf, type MapLayout, type PlacedNode } from './map-layout';

/** The map as the author has it: what it was read from, with the types and the suggestions she has on. */
export interface Shown {
  readonly view: MapView;
  readonly filters: ReadonlyMap<string, boolean>;
  readonly suggestions: boolean;
}

/** A line of a root's card: who it is with and what kind, and both in one name for a screen reader. */
export interface LineRow {
  readonly id: string;
  readonly with: string;
  readonly kind: string;
  readonly name: string;
}

/** Each type the roots have one of, counted, in the kit's order and words: «2 personajes», «1 lugar». */
function counted(roots: readonly RootSummary[], kinds: readonly RootType[]): string[] {
  const counts = new Map<string, number>();
  for (const root of roots) counts.set(root.typeId, (counts.get(root.typeId) ?? 0) + 1);
  return kinds.flatMap((kind) => {
    const total = counts.get(kind.id);
    return total ? [`${total} ${(total === 1 ? kind.label : kind.plural).toLocaleLowerCase('es')}`] : [];
  });
}

/** What the root is joined to, counted by type as «Alrededor de» would draw it: «7 personajes · 4 secretos». */
export function joinedTo({ view, filters, suggestions }: Shown, id: string): string {
  return counted(aroundRoots(view, filters, suggestions, id), view.types).join(' · ');
}

/** What «Alrededor de» draws, in a sentence: «Alrededor de Nora: 5 personas, 2 lugares y 1 secreto. «Todo» dibuja todas.» */
export function aroundSentence({ view, filters, suggestions }: Shown, centre: RootSummary): string {
  const parts = counted(aroundRoots(view, filters, suggestions, centre.id), view.types);
  const list = parts.length > 1 ? `${parts.slice(0, -1).join(', ')} y ${parts.at(-1)}` : (parts[0] ?? es.maps.nothingAround);
  return fill(es.maps.aroundSummary, { name: centre.name, list });
}

/** What the root knows, short: «Las cartas y 3 más». */
export function knowsShort(root: PlacedNode): string {
  const facts = root.node.facts.filter((fact) => fact.state === 'known' && !fact.suspects);
  if (!facts.length) return '';
  return facts.length === 1 ? facts[0].name : fill(es.maps.knowsShort, { first: facts[0].name, count: String(facts.length - 1) });
}

/** The lines that start or end at a root, as its card lists them: the same list in every view, each with its label. */
export function lineRows(shown: Shown, layout: MapLayout, id: string): LineRow[] {
  const nodes = new Map(layout.nodes.map((node) => [node.node.root.id, node]));
  return linesOf(shown.view, shown.filters, shown.suggestions, id).flatMap((edge) => {
    const other = nodes.get(edge.from === id ? edge.to : edge.from);
    if (!other) return [];
    const kind = edge.label ?? (edge.kind === 'suggested' ? es.maps.lineKinds.suggested : isRelation(edge) ? es.maps.lineNoLabel : es.maps.lineKinds.link);
    return [{ id: edgeKey(edge), with: other.node.root.name, kind, name: fill(es.maps.lineWith, { name: other.node.root.name, kind }) }];
  });
}
