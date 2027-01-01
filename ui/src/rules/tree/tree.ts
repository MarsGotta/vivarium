// Plain TypeScript, no framework: which rows of the navigator are on screen, and where each one sits.
import { agree, es, fill } from '../../copy/es';
import type { BranchNode, BranchView } from '../../engine/bindings';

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

/**
 * A branch as a list names it: «8 (III) · Nora», its code and its title. A part with none of its own takes that of the chapter its code
 * names by number alone; what is already in the code is not said twice.
 */
export function listName(node: BranchNode, nodes: readonly BranchNode[]): string {
  const holder = node.code === node.short ? undefined : nodes.find((one) => one.id === node.parentId);
  const title = node.name ?? node.title ?? holder?.title;
  return title && !node.code.includes(title) ? `${node.code} · ${title}` : node.code;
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
  // A folder keeps the place of its arrow when it holds nothing: it lines up with the folders beside it.
  if (node.container || node.folder) return container(node.depth);
  return node.depth === 0 ? container(0) + 22 : container(node.depth - 1) + 22;
}

/** The row `delta` places away from `id` among the visible ones, or null at either end. */
export function neighbour(rows: readonly BranchNode[], id: string, delta: number): BranchNode | null {
  const at = rows.findIndex((row) => row.id === id);
  if (at === -1) return null;
  return rows[at + delta] ?? null;
}

const has = (nodes: readonly BranchNode[], id: string): boolean => nodes.some((node) => node.id === id);

/**
 * The row next to a branch that left the tree, before it first and then after it, that is still there with a text to open. For one that
 * was folded away it is the row that holds it, or the next to that one. None when it was no branch.
 */
export function neighbourKept(before: readonly BranchNode[], id: string, after: readonly BranchNode[], expanded: ReadonlySet<string>): string | null {
  const rows = visibleNodes(before, expanded);
  const inside = [id, ...ancestorsOf(before, id)];
  const next = rows.findLastIndex((row) => inside.includes(row.id)) + 1;
  if (next === 0) return null;
  const around = [...rows.slice(0, next).reverse(), ...rows.slice(next)];
  return around.find((row) => !row.headless && has(after, row.id))?.id ?? null;
}

/** What the tree and the kind of work say of a text, which can change with nothing written in it. */
const placeOf = ({ id, level, label, reference, trail, publishable }: BranchView): string =>
  JSON.stringify([id, level, label, reference, trail, publishable]);

/**
 * What became of the text in the editor, `shown`, once Vivarium wrote in the work, whose tree was `before` and is `after`: `text` is the
 * same one as its file is now, null when there is no file any more. A branch the tree has no more is gone, whatever its file holds.
 */
export function becameOf(
  shown: { readonly view: BranchView; readonly revision: string }, text: BranchView | null, before: readonly BranchNode[], after: readonly BranchNode[],
): 'gone' | 'elsewhere' | 'rewritten' | 'same' {
  if (!text || (has(before, shown.view.id) && !has(after, text.id))) return 'gone';
  if (placeOf(text) !== placeOf(shown.view)) return 'elsewhere';
  return text.revision === shown.revision ? 'same' : 'rewritten';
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

export type BranchMenuId = 'open' | 'after' | 'rename' | 'type' | 'draft' | 'review' | 'publish' | 'outputs' | 'reveal' | 'archive' | 'delete';

/** One entry of the menu a branch row opens. */
export interface BranchMenuItem {
  readonly id: BranchMenuId;
  readonly label: string;
  /** Why it cannot be chosen now, shown as its hint; null when it can. */
  readonly blocked: string | null;
  /** A word at its end that says it waits for something, «Sin IA», so a greyed entry reads as an entry, not a heading. */
  readonly hint: string | null;
  readonly danger: boolean;
  /** Whether a line separates it from the entries before. */
  readonly separated: boolean;
}

/** What the menu needs to know of the AI: the draft needs it. */
export interface MenuAi {
  readonly connected: boolean;
}

/** Whether the branch, or something inside it, is published: nothing published is archived. */
export function holdsPublished(nodes: readonly BranchNode[], node: BranchNode): boolean {
  if (node.status === 'published' && !node.container) return true;
  return nodes.some((other) => !other.container && other.status === 'published' && ancestorsOf(nodes, other.id).includes(node.id));
}

/** How many branches sit inside a branch, at any depth: the pieces that go with it when it is deleted. */
export function pieceCount(nodes: readonly BranchNode[], node: BranchNode): number {
  return nodes.filter((other) => ancestorsOf(nodes, other.id).includes(node.id)).length;
}

/** What a part offers besides the common entries: draft, review, mark as published, and the outputs. */
function publishableItems(
  node: BranchNode,
  ai: MenuAi,
  item: (id: BranchMenuId, label: string, extra?: Partial<Pick<BranchMenuItem, 'blocked' | 'danger' | 'separated' | 'hint'>>) => BranchMenuItem,
): BranchMenuItem[] {
  const copy = es.branchMenu;
  const needsAi = ai.connected ? null : copy.needsAi;
  const hint = ai.connected ? null : copy.noAi;
  const published = node.status === 'published';
  // Approved text is locked: nothing is drafted into it, though it can still be reviewed and published.
  const locked = node.status === 'approved' || node.status === 'scheduled';
  const items: BranchMenuItem[] = [];
  // MenusEscribir draws «Pedir borrador» on every part: on protected text it is there, greyed, saying why.
  if (published || locked) items.push(item('draft', copy.draft, { blocked: copy.draftProtected, hint, separated: true }));
  else items.push(item('draft', copy.draft, { blocked: needsAi, hint, separated: true }));
  // «Revisar» works without AI too: what it asks of one is chosen in its panel.
  items.push(item('review', copy.review));
  if (!published) items.push(item('publish', fill(copy.publish, { published: agree(es.status.published, node.level.gender) })));
  items.push(item('outputs', copy.outputs));
  return items;
}

/** Why a branch cannot be archived or deleted: it is published, or it holds something that is. Null when it can. */
function publishedBlock(node: BranchNode, nodes: readonly BranchNode[], published: string): string | null {
  if (node.container) return holdsPublished(nodes, node) ? es.branchMenu.blockedInside : null;
  return node.status === 'published' ? published : null;
}

/**
 * The menu of a branch row, as MenusEscribir draws it. A part that is still a draft can be drafted, reviewed
 * and marked as published; a published part cannot be archived and says why; a container only opens, adds
 * a sibling after it, renames, shows in the Finder and archives.
 */
export function branchMenu(node: BranchNode, nodes: readonly BranchNode[], ai: MenuAi): BranchMenuItem[] {
  const copy = es.branchMenu;
  const gender = node.level.gender;
  const item = (id: BranchMenuId, label: string, extra: Partial<Pick<BranchMenuItem, 'blocked' | 'danger' | 'separated' | 'hint'>> = {}): BranchMenuItem =>
    ({ id, label, blocked: null, hint: null, danger: false, separated: false, ...extra });
  const items: BranchMenuItem[] = [
    item('open', copy.open),
    item('after', fill(copy.after, { new: agree(es.newBranch.new, node.typed ? gender : 'feminine'), noun: node.typed ? node.level.noun : 'rama' })),
    item('rename', copy.rename),
    item('type', copy.type, { blocked: node.status === 'published' ? es.branchType.published : null }),
  ];
  if (node.publishable) items.push(...publishableItems(node, ai, item));
  items.push(item('reveal', copy.reveal, { separated: true }));
  // Red only on what deletes (Diseño, «El rojo solo aparece al borrar»): archiving keeps the file.
  items.push(item('archive', copy.archive, { blocked: publishedBlock(node, nodes, copy.blockedPublished) }));
  items.push(item('delete', copy.delete, { danger: true, blocked: publishedBlock(node, nodes, copy.blockedPublishedDelete) }));
  return items;
}
