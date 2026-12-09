// Plain TypeScript, no framework: which rows of the navigator are on screen, and where each one sits.
import type { BranchNode } from '../engine/bindings';

/** The rows whose every ancestor is expanded, in tree order. */
export function visibleNodes(nodes: readonly BranchNode[], expanded: ReadonlySet<string>): BranchNode[] {
  const hidden = new Set<string>();
  const visible: BranchNode[] = [];
  for (const node of nodes) {
    const parent = node.parentId;
    if (parent !== null && (hidden.has(parent) || !expanded.has(parent))) {
      hidden.add(node.id);
      continue;
    }
    visible.push(node);
  }
  return visible;
}

/** The ids of every ancestor of a node, nearest first. */
export function ancestorsOf(nodes: readonly BranchNode[], id: string): string[] {
  const byId = new Map(nodes.map((node) => [node.id, node] as const));
  const ancestors: string[] = [];
  let parent = byId.get(id)?.parentId ?? null;
  while (parent !== null) {
    ancestors.push(parent);
    parent = byId.get(parent)?.parentId ?? null;
  }
  return ancestors;
}

/** Where the author left off: the last branch still a draft, whose containers open when the work does. */
export function placeToResume(nodes: readonly BranchNode[]): string | null {
  return nodes.findLast((node) => node.status === 'draft')?.id ?? null;
}

/** The left padding of a row, in pixels, as drawn: a leaf's text lines up with its parent's label. */
export function indentOf(node: BranchNode): number {
  const container = (depth: number): number => 8 + 16 * depth;
  if (node.container) return container(node.depth);
  return node.depth === 0 ? container(0) + 22 : container(node.depth - 1) + 22;
}

/** The row `delta` places away from `id` among the visible ones, or null at either end. */
export function neighbour(rows: readonly BranchNode[], id: string, delta: number): BranchNode | null {
  const at = rows.findIndex((row) => row.id === id);
  if (at === -1) return null;
  return rows[at + delta] ?? null;
}

export type RowAction = 'expand' | 'collapse' | 'parent' | 'next' | 'previous' | 'none';

const MOVES: Readonly<Record<string, RowAction>> = { ArrowDown: 'next', ArrowUp: 'previous' };

function rightArrow(node: BranchNode, expanded: boolean): RowAction {
  if (!node.container) return 'none';
  return expanded ? 'next' : 'expand';
}

function leftArrow(node: BranchNode, expanded: boolean): RowAction {
  if (node.container && expanded) return 'collapse';
  return node.parentId === null ? 'none' : 'parent';
}

/** What a key does on a row of the navigator: arrows move and open out, as a tree should. */
export function rowKey(key: string, node: BranchNode, expanded: boolean): RowAction {
  if (key === 'ArrowRight') return rightArrow(node, expanded);
  if (key === 'ArrowLeft') return leftArrow(node, expanded);
  return MOVES[key] ?? 'none';
}
