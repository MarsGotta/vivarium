// Plain TypeScript, no framework: what the root pages say about how a root connects to the rest of the work.
import { es, fill } from '../copy/es';
import type { BranchNode, LedgerRow, MapEdgeDetail, MapView, RelationScenes } from '../engine/bindings';

/** Whether a chapter (or episode) has something in it that is published, only drafts, or nothing. */
export type Presence = 'published' | 'draft' | 'none';

/** The two letters a person's avatar shows: the first letters of the first and the last name. */
export function initials(name: string): string {
  const words = name.split(/\s+/).filter((word) => /\p{L}/u.test(word));
  const [first] = words;
  if (!first) return '';
  const last = words.length > 1 ? words[words.length - 1] ?? '' : '';
  return `${[...first][0] ?? ''}${[...last][0] ?? ''}`.toLocaleUpperCase('es');
}

/**
 * The branches that hold the parts: a container with at least one branch of text in it and no container of its own. A container
 * that holds both (an episode with its eve and its chapters) is not one: its own texts stand outside the chapters.
 */
export function chaptersOf(nodes: readonly BranchNode[]): BranchNode[] {
  const holders = new Set(nodes.filter((node) => !node.container && node.parentId !== null).map((node) => node.parentId));
  const groups = new Set(nodes.filter((node) => node.container && node.parentId !== null).map((node) => node.parentId));
  return nodes.filter((node) => node.container && holders.has(node.id) && !groups.has(node.id));
}

function stateOf(nodes: readonly BranchNode[], hit: ReadonlySet<string>, chapter: BranchNode): Presence {
  const parts = nodes.filter((node) => node.parentId === chapter.id && !node.container && hit.has(node.id));
  if (!parts.length) return 'none';
  // Published (or approved where the work comes out together) as soon as one of the parts that hold it is, the rule Métricas has: one count of published chapters on every screen.
  return parts.some((part) => part.firm) ? 'published' : 'draft';
}

/** One cell per chapter, in reading order: where the given branches are, and whether all of them are published. */
export function chapterStrip(nodes: readonly BranchNode[], branchIds: ReadonlySet<string>): { chapter: BranchNode; state: Presence }[] {
  return chaptersOf(nodes).map((chapter) => ({ chapter, state: stateOf(nodes, branchIds, chapter) }));
}

/** How many chapters have the branches in them, and the label of the last one. */
export function appearances(strip: readonly { chapter: BranchNode; state: Presence }[]): { chapters: number; last: string | null } {
  const seen = strip.filter((cell) => cell.state !== 'none');
  return { chapters: seen.length, last: seen.at(-1)?.chapter.label ?? null };
}

/** How many of one kind of place hold mentions or scenes: chapters, eves, plans… with the words that say one and many. */
export interface PlaceCount {
  readonly count: number;
  readonly one: string;
  readonly many: string;
}

/** The words for a text of a kind that holds the plan («plan», «planes»): its kind's own noun would name the whole episode. */
export interface PlanWords {
  readonly one: string;
  readonly many: string;
}

/**
 * How a root is mentioned, said once for the whole page and honestly: how many mentions, where they stand (the chapters the strip
 * draws, then every other kind of text, an eve or a plan, by its own name) and the last part, in short.
 */
export interface MentionTally {
  readonly count: number;
  readonly chapters: number;
  readonly places: readonly PlaceCount[];
  readonly last: string | null;
}

/** Where a list of texts stands: how many chapters hold them, then each other kind of text by name, in reading order. */
export function placesOf(nodes: readonly BranchNode[], branchIds: readonly string[], plan: PlanWords): PlaceCount[] {
  const chapters = new Set(chaptersOf(nodes).map((chapter) => chapter.id));
  const byId = new Map(nodes.map((node) => [node.id, node] as const));
  const places = new Map<string, { count: number; one: string; many: string; seen: Set<string> }>();
  const add = (key: string, words: { one: string; many: string }, id: string): void => {
    const place = places.get(key) ?? { count: 0, ...words, seen: new Set<string>() };
    if (!place.seen.has(id)) place.count += 1;
    place.seen.add(id);
    places.set(key, place);
  };
  for (const node of nodes.filter((item) => branchIds.includes(item.id))) {
    const parent = node.parentId === null ? undefined : byId.get(node.parentId);
    // A chapter's own text and its parts are the chapter: it counts once.
    const chapter = chapters.has(node.id) ? node : parent && chapters.has(parent.id) ? parent : undefined;
    if (chapter) add('', { one: chapter.level.noun, many: chapter.level.plural }, chapter.id);
    else if (node.level.holdsPlan) add(`plan:${node.level.id}`, plan, node.id);
    else add(node.level.id, { one: node.level.noun, many: node.level.plural }, node.id);
  }
  // The chapters the strip draws come first, then the other kinds of text in reading order.
  return [...places].sort(([a], [b]) => Number(a !== '') - Number(b !== '')).map(([, { count, one, many }]) => ({ count, one, many }));
}

/** The one tally of a root's mentions every part of its page says: its places counted as its own list holds them. */
export function mentionTally(nodes: readonly BranchNode[], branchIds: readonly string[], plan: PlanWords): MentionTally {
  const found = appearances(chapterStrip(nodes, new Set(branchIds)));
  const hit = new Set(branchIds);
  // The last part that names it, by its full name as everywhere («18 · Aida (III)»).
  const last = nodes.filter((node) => hit.has(node.id)).at(-1);
  return { count: branchIds.length, chapters: found.chapters, places: placesOf(nodes, [...hit], plan), last: last?.short ?? found.last };
}

/** «1 capítulo y 2 vísperas»: each place with its count, the last after «y». */
export function placesLine(places: readonly PlaceCount[], and: string): string {
  return spokenList(places.map((place) => `${place.count} ${place.count === 1 ? place.one : place.many}`), and);
}

/** The words a relationship is drawn with, when the author gave it some: its own name is not a label. */
export function relationLabel(label: string | null, relationName: string | undefined): string | null {
  const words = label?.trim() ?? '';
  return words && words !== relationName ? words : null;
}

/** «a, b y c»: the items said one after the other, the last one with «y». */
export function spokenList(items: readonly string[], and: string): string {
  if (items.length < 2) return items.join('');
  return `${items.slice(0, -1).join(', ')}${and}${items.at(-1) ?? ''}`;
}

/** How the strip of a relationship counts its scenes: those in the chapters it draws, in how many of them, and the kinds of text that hold the rest. */
export interface SceneTally {
  readonly inside: number;
  readonly chapters: number;
  /** The plural of each kind of text outside every chapter that holds some (an episode's eve, its plan), in reading order. */
  readonly outside: readonly string[];
}

/**
 * The scenes counted in the unit the strip draws, one dot per chapter: how many stand in those chapters and how many chapters hold
 * them. A scene in a text outside every chapter (an episode's eve or plan) has no dot, so it is not counted here; the list of every
 * scene still holds it.
 */
export function sceneTally(nodes: readonly BranchNode[], parts: readonly { readonly branchId: string; readonly count: number }[], plan: PlanWords): SceneTally {
  const chapters = new Set(chaptersOf(nodes).map((chapter) => chapter.id));
  const byId = new Map(nodes.map((node) => [node.id, node] as const));
  const lit = new Set<string>();
  const outside = new Set<string>();
  let inside = 0;
  for (const part of parts.filter((item) => item.count > 0)) {
    const node = byId.get(part.branchId);
    const parent = node?.parentId ?? '';
    if (chapters.has(parent)) {
      inside += part.count;
      lit.add(parent);
    } else if (node?.level.plural) {
      outside.add(node.level.holdsPlan ? plan.many : node.level.plural);
    }
  }
  return { inside, chapters: lit.size, outside: [...outside] };
}

/** «23, en 6 capítulos»: the scenes a relationship keeps, counted as its page and the Map count them; none to say without any. */
export function togetherSaid(found: RelationScenes, nodes: readonly BranchNode[]): string | null {
  const counts = found.parts.map((part) => ({ branchId: part.branchId, count: part.scenes.filter((scene) => !scene.setAside).length }));
  const tally = sceneTally(nodes, counts, es.roots.connections.plan);
  if (!tally.chapters) return found.scenes ? String(found.scenes) : null;
  const group = tally.chapters === 1 ? found.noun : found.plural;
  return fill(es.maps.edge.togetherValue, { count: String(tally.inside), groups: String(tally.chapters), group });
}

/** Scenes in common mean something between two people; a link to a place has none to count. */
export function sharedSaid(found: MapEdgeDetail): string | null {
  return found.first.person && found.second.person && found.scenes ? String(found.scenes) : null;
}

export interface EpisodeDots {
  readonly id: string;
  readonly label: string;
  readonly dots: readonly { chapter: BranchNode; state: Presence }[];
}

/** The chapters grouped by the branch they sit in (the episode), for the strip a relationship draws. */
export function episodeDots(nodes: readonly BranchNode[], branchIds: ReadonlySet<string>): EpisodeDots[] {
  const byId = new Map(nodes.map((node) => [node.id, node] as const));
  const groups = new Map<string, EpisodeDots & { dots: { chapter: BranchNode; state: Presence }[] }>();
  for (const cell of chapterStrip(nodes, branchIds)) {
    const parent = cell.chapter.parentId === null ? cell.chapter : byId.get(cell.chapter.parentId);
    const key = parent?.id ?? '';
    const group = groups.get(key) ?? { id: key, label: parent?.numberText ?? parent?.label ?? '', dots: [] };
    group.dots.push(cell);
    groups.set(key, group);
  }
  return [...groups.values()];
}

export interface RelationLine {
  readonly relationId: string;
  readonly other: { readonly id: string; readonly name: string };
  readonly label: string | null;
}

/** The relationships of a root as the map draws them: who it is joined with and under what label. */
export function relationsOf(view: MapView, rootId: string): RelationLine[] {
  const names = new Map(view.nodes.map(({ root }) => [root.id, root.name]));
  const seen = new Set<string>();
  const lines: RelationLine[] = [];
  for (const edge of view.edges) {
    if (edge.kind !== 'relationship' || !edge.relationshipId) continue;
    const other = edge.from === rootId ? edge.to : edge.to === rootId ? edge.from : null;
    if (!other || seen.has(edge.relationshipId)) continue;
    seen.add(edge.relationshipId);
    lines.push({ relationId: edge.relationshipId, other: { id: other, name: names.get(other) ?? other }, label: edge.label });
  }
  return lines;
}

export interface Known {
  readonly secret: string;
  readonly since: string | null;
}

/** The secrets a person is declared to know, with where they come to know them. */
export function knownBy(rows: readonly LedgerRow[], name: string): Known[] {
  return rows.flatMap((row) => {
    const hit = row.knows.find((who) => who.name === name);
    return hit ? [{ secret: row.name, since: hit.since }] : [];
  });
}
