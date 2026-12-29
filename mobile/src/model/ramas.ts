// Ramas: the tree of the open work as the phone and the tablet list it, from the payloads the Mac's navigator gets.
import { plainText } from '@ui/rules/plain';
import { branches, sync } from './copy';
import type { BranchNode, Resume, TypeInfo, WorkSummary, WorkView } from './payload';
import { unitOf } from './library';

export interface FollowCard {
  readonly eyebrow: string;
  /** The branch on one short line: «Capítulo 7 (I)». */
  readonly title: string;
  /** The first line of «Dónde estamos» in plain words, when the work has it. */
  readonly line: string | null;
  readonly branchId: string | null;
}

export interface BranchRow {
  readonly id: string;
  readonly depth: number;
  readonly label: string;
  /** The word on the right: a state, how many parts it holds, or «Hay que elegir» when it waits. */
  readonly meta: string | null;
  /** Holds other branches and can open. */
  readonly container: boolean;
  readonly open: boolean;
  /** The outermost branch that is open, drawn in bold. */
  readonly strong: boolean;
  /** Both devices changed its text, or a text inside it while it is closed, and it waits for her choice. */
  readonly waits: boolean;
  /** The branch that holds it: its siblings are those it can be dragged among. */
  readonly parentId: string | null;
  /** Nothing of it is published, so it can be moved. */
  readonly movable: boolean;
}

/** Whether a text of the work, by its id, is one both devices changed and waits for her choice. */
export type Waits = (id: string) => boolean;
const NOTHING_WAITS: Waits = () => false;

export interface RamasModel {
  readonly title: string;
  readonly follow: FollowCard | null;
  /** «Episodios y partes». */
  readonly heading: string;
  readonly rows: readonly BranchRow[];
}

const capital = (word: string) => (word ? `${word[0]?.toLocaleUpperCase('es') ?? ''}${word.slice(1)}` : word);

/** The word a leaf says: «publicada», «borrador», or the quiet «por escribir» of a branch that holds nothing yet. */
export function stateWord(node: BranchNode): string | null {
  const feminine = node.level.gender === 'feminine';
  switch (node.status) {
    case 'published':
      return feminine ? 'publicada' : 'publicado';
    case 'draft':
      return 'borrador';
    case 'approved':
      return feminine ? 'aprobada' : 'aprobado';
    case 'scheduled':
      return feminine ? 'programada' : 'programado';
    default:
      return null;
  }
}

/** The ids of every ancestor of a branch, nearest first. */
export function ancestorsOf(nodes: readonly BranchNode[], id: string): string[] {
  const byId = new Map(nodes.map((node) => [node.id, node] as const));
  const found: string[] = [];
  let parent = byId.get(id)?.parentId ?? null;
  while (parent !== null) {
    found.push(parent);
    parent = byId.get(parent)?.parentId ?? null;
  }
  return found;
}

/** The branches open when the tree is first shown: the way down to the branch she follows. */
export function openAtStart(nodes: readonly BranchNode[], resume: Resume | null): ReadonlySet<string> {
  const id = resume?.follow?.branchId;
  return new Set(id ? ancestorsOf(nodes, id) : []);
}

/** The rows on screen: every branch whose ancestors are all open, in tree order. */
export function visibleRows(
  nodes: readonly BranchNode[],
  open: ReadonlySet<string>,
  unit: TypeInfo | null,
  waits: Waits = NOTHING_WAITS,
): BranchRow[] {
  const rows: BranchRow[] = [];
  // The branches above a text that waits: closed, they say so for it.
  const holdsOne = new Set(nodes.filter((node) => waits(node.id)).flatMap((node) => ancestorsOf(nodes, node.id)));
  const hidden = new Set<string>();
  for (const node of nodes) {
    if (node.parentId !== null && (hidden.has(node.parentId) || !open.has(node.parentId))) {
      hidden.add(node.id);
      continue;
    }
    const expanded = node.container && open.has(node.id);
    const waiting = waits(node.id) || (!expanded && holdsOne.has(node.id));
    rows.push({
      id: node.id,
      depth: node.depth,
      label: node.label,
      meta: waiting ? sync.mark : node.container ? (expanded ? null : holds(nodes, node, unit)) : stateWord(node),
      container: node.container,
      open: expanded,
      strong: expanded && node.depth === 0,
      waits: waiting,
      parentId: node.parentId,
      movable: node.movable,
    });
  }
  return rows;
}

/** «3 partes»: how many publishable branches a closed one holds, or «por escribir» when it holds none. */
function holds(nodes: readonly BranchNode[], node: BranchNode, unit: TypeInfo | null): string {
  const inside = nodes.filter((other) => other.level.id === unit?.id && ancestorsOf(nodes, other.id).includes(node.id));
  if (!unit || inside.length === 0) return branches.toWrite;
  return `${inside.length} ${inside.length === 1 ? unit.noun : unit.plural}`;
}

/** «Episodios y partes»: the outermost level and the one that is published. */
export function headingOf(view: WorkView): string {
  const outer = view.nodes.find((node) => node.depth === 0)?.level;
  const unit = unitOf(view);
  if (outer && unit && outer.id !== unit.id) return `${capital(outer.plural)} y ${unit.plural}`;
  return capital((outer ?? unit)?.plural ?? '');
}

export function ramasModel(
  view: WorkView,
  summary: WorkSummary,
  resume: Resume | null,
  open: ReadonlySet<string>,
  waits: Waits = NOTHING_WAITS,
): RamasModel {
  const followed = summary.followed;
  return {
    title: view.title,
    follow: followed
      ? {
          eyebrow: branches.following,
          title: followed.short,
          line: plainText(summary.whereWeAre?.split('\n')[0] ?? '') || null,
          branchId: resume?.follow?.branchId ?? null,
        }
      : null,
    heading: headingOf(view),
    rows: visibleRows(view.nodes, open, unitOf(view), waits),
  };
}

/** Where a row dragged `dy` points from its place lands among its siblings: before or after one of them, or nowhere. */
export function dropOf(rows: readonly BranchRow[], heights: (id: string) => number, id: string, dy: number): { readonly kind: 'before' | 'after'; readonly target: string } | null {
  const tops = new Map<string, number>();
  let top = 0;
  for (const row of rows) {
    tops.set(row.id, top);
    top += heights(row.id);
  }
  const moved = rows.find((row) => row.id === id);
  if (!moved) return null;
  const siblings = rows.filter((row) => row.parentId === moved.parentId);
  const from = siblings.indexOf(moved);
  const at = (tops.get(id) ?? 0) + dy;
  const nearest = siblings.reduce((best, row, index) => (Math.abs((tops.get(row.id) ?? 0) - at) < Math.abs((tops.get(siblings[best]!.id) ?? 0) - at) ? index : best), from);
  return nearest === from ? null : { kind: nearest > from ? 'after' : 'before', target: siblings[nearest]!.id };
}
