// A root's card, as the iPhone and the iPad draw it (P6): who it is, its sheet, what it is connected to and where it is named.
import type { BranchNode, MapView, RootCatalogue, RootMentions, RootRelation, RootSummary, RootValue, RootView } from '@engine/bindings';
import { episodeDots, initials } from '@ui/rules/connections';
import { valuePieces, type ValuePiece } from '@ui/rules/roots';
import { fill } from '@ui/copy/es';

import { roots as words } from './copy';
import { scenesTogether } from './roots-list';

export interface FieldLine {
  readonly label: string;
  /** The value in pieces: the words, and which of them open another root. */
  readonly pieces: readonly ValuePiece[];
}

export interface ConnectionLine {
  readonly key: string;
  /** The root the row opens. */
  readonly rootId: string;
  readonly title: string;
  /** «Relación · 14 escenas juntas», or nothing for a link. */
  readonly detail: string | null;
  /** What the line says, or the kind of root at its other end. */
  readonly meta: string | null;
  /** The glyph of a row that has one: places, objects and secrets. */
  readonly icon: string | null;
}

export interface AppearanceBar {
  readonly label: string;
  /** 0 when the root is named in none of its chapters, up to 1 when it is named in all of them. */
  readonly share: number;
}

export interface RootCardModel {
  readonly id: string;
  readonly name: string;
  readonly initials: string;
  readonly person: boolean;
  readonly typeId: string;
  readonly typeLabel: string;
  /** «Personaje · Protagonista; narra los capítulos pares». */
  readonly subtitle: string;
  readonly tags: readonly string[];
  readonly fields: readonly FieldLine[];
  readonly connections: readonly ConnectionLine[];
  readonly appearances: readonly AppearanceBar[];
  /** The plural of its type: what the back link says. */
  readonly back: string;
}

/** The keys a card keeps out of its sheet: the sources, and the words the header says elsewhere. */
const QUIET_KEYS = new Set(['sources', 'x-vivarium-role', 'x-vivarium-between', 'x-vivarium-label']);

function textOf(value: RootValue): string {
  if (value.field.structured) {
    return value.records.map((row) => row.map((cell) => cell.label).filter(Boolean).join(' · ')).filter(Boolean).join(', ');
  }
  return value.values.filter((text) => text.trim() !== '').join(' · ');
}

/** The sheet of the root: each field that has something in it, with the words that name another root marked. */
export function fieldLines(view: RootView, known: ReadonlySet<string>): FieldLine[] {
  return view.fields
    .filter((value) => !QUIET_KEYS.has(value.field.key))
    .flatMap((value) => {
      const text = textOf(value);
      if (!text) return [];
      return [{ label: value.field.label, pieces: valuePieces(text, view.summary.id, known) }];
    });
}

/** The first words of what a root is, as its subtitle says it: its kind and its role. */
export function subtitleOf(view: RootView, typeLabel: string): string {
  const role = view.fields.find((value) => value.field.key === 'x-vivarium-role');
  const said = role ? textOf(role) : '';
  return said ? `${typeLabel} · ${said}` : typeLabel;
}

/**
 * What the root is connected to: the relations it takes part in, with the scenes each pair shares, and the lines the map draws
 * from it to places, objects and secrets. A line the scenes only suggest is not a connection.
 */
export function connectionsOf(
  rootId: string,
  catalogue: RootCatalogue,
  relations: readonly RootRelation[],
  scenes: ReadonlyMap<string, number>,
  map: MapView | null,
): ConnectionLine[] {
  const byId = new Map(catalogue.roots.map((root) => [root.id, root] as const));
  const types = new Map(catalogue.types.map((type) => [type.id, type] as const));
  const lines: ConnectionLine[] = [];
  const seen = new Set<string>();
  for (const relation of relations) {
    const other = byId.get(relation.otherId);
    if (!other) continue;
    seen.add(other.id);
    lines.push({
      key: relation.relationId,
      rootId: relation.relationId,
      title: other.name,
      detail: `${words.card.relation} · ${scenesTogether(scenes.get(relation.relationId) ?? 0)}`,
      meta: relation.label,
      icon: null,
    });
  }
  for (const edge of map?.edges ?? []) {
    if (edge.kind === 'suggested' || edge.kind === 'relationship') continue;
    const otherId = edge.from === rootId ? edge.to : edge.to === rootId ? edge.from : null;
    const other = otherId ? byId.get(otherId) : undefined;
    if (!other || seen.has(other.id)) continue;
    seen.add(other.id);
    const type = types.get(other.typeId);
    lines.push({
      key: `${edge.from}|${edge.to}`,
      rootId: other.id,
      title: other.name,
      detail: null,
      meta: edge.label ?? type?.label ?? null,
      icon: type?.icon ?? null,
    });
  }
  return lines;
}

/**
 * One bar for each outermost branch (the episode): how many of its chapters hold the given branches, in their own text or in
 * one of their parts.
 */
export function barsOf(nodes: readonly BranchNode[], branchIds: ReadonlySet<string>): AppearanceBar[] {
  const lit = new Set<string>();
  for (const node of nodes) {
    if (!branchIds.has(node.id)) continue;
    lit.add(node.id);
    if (node.parentId !== null) lit.add(node.parentId);
  }
  return episodeDots(nodes, lit).map((group) => ({
    label: group.label,
    share: group.dots.length ? group.dots.filter((dot) => lit.has(dot.chapter.id)).length / group.dots.length : 0,
  }));
}

/** Where the root is named, by episode. */
export function appearancesOf(nodes: readonly BranchNode[], mentions: RootMentions | null): AppearanceBar[] {
  return barsOf(nodes, new Set((mentions?.rows ?? []).map((row) => row.branchId)));
}

export function rootCard(input: {
  readonly view: RootView;
  readonly catalogue: RootCatalogue;
  readonly relations: readonly RootRelation[];
  readonly scenes: ReadonlyMap<string, number>;
  readonly map: MapView | null;
  readonly mentions: RootMentions | null;
  readonly nodes: readonly BranchNode[];
}): RootCardModel {
  const { view, catalogue } = input;
  const summary: RootSummary = view.summary;
  const type = catalogue.types.find((item) => item.id === summary.typeId);
  const known = new Set(catalogue.roots.map((root) => root.id));
  const typeLabel = type?.label ?? summary.typeId;
  return {
    id: summary.id,
    name: summary.name,
    initials: initials(summary.name),
    person: Boolean(type?.relationMember),
    typeId: summary.typeId,
    typeLabel,
    subtitle: subtitleOf(view, typeLabel),
    tags: summary.aliases,
    fields: fieldLines(view, known),
    connections: connectionsOf(summary.id, catalogue, input.relations, input.scenes, input.map),
    appearances: appearancesOf(input.nodes, input.mentions),
    back: type?.plural ?? words.other,
  };
}

/** «14 escenas juntas» etc. are said by `scenesTogether`; this says where a relation row opens. */
export function relationSummary(count: number, groups: number, noun: string, plural: string): string {
  return fill(count === 1 ? words.relation.sceneIn : words.relation.scenes, { count: String(count), groups: String(groups), group: groups === 1 ? noun : plural });
}
