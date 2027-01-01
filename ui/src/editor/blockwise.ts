// Turns one document into another, a top-level block at a time, so that what the editor holds in the blocks that stay
// (the caret, the steps of the undo history) is mapped through the change instead of being thrown away.
import type { Node as ProseNode } from '@tiptap/pm/model';
import type { Transaction } from '@tiptap/pm/state';
import { BLOCK_ID, FIXED } from '../rules/writing/blocks';
import { MARK_ID } from '../rules/writing/release';

/** The most pairs of blocks the matching weighs; beyond it the stretch that differs is replaced whole. */
const MATCH_LIMIT = 250_000;

type Op = { kind: 'keep'; from: ProseNode; to: ProseNode } | { kind: 'drop'; from: ProseNode } | { kind: 'add'; to: ProseNode };

/** What the engine calls a block and the line of its mark. */
const NAMES = [BLOCK_ID, MARK_ID];

/** Whether two blocks hold the same thing: the engine numbers its blocks again each time it opens a part, so ids do not count. */
function same(a: ProseNode, b: ProseNode): boolean {
  if (a.type !== b.type || !a.content.eq(b.content)) return false;
  const keys = new Set([...Object.keys(a.attrs), ...Object.keys(b.attrs)]);
  for (const name of NAMES) keys.delete(name);
  return [...keys].every((key) => JSON.stringify(a.attrs[key]) === JSON.stringify(b.attrs[key]));
}

function children(doc: ProseNode): ProseNode[] {
  const nodes: ProseNode[] = [];
  doc.forEach((node) => nodes.push(node));
  return nodes;
}

/** What turns the blocks `before` into the blocks `after`: the ones that stay, the ones that go and the ones that come. */
function operations(before: readonly ProseNode[], after: readonly ProseNode[]): Op[] {
  let head = 0;
  while (head < before.length && head < after.length && same(before[head] as ProseNode, after[head] as ProseNode)) head += 1;
  let tail = 0;
  while (tail < before.length - head && tail < after.length - head && same(before[before.length - 1 - tail] as ProseNode, after[after.length - 1 - tail] as ProseNode)) tail += 1;
  const ops: Op[] = [];
  const keep = (from: ProseNode, to: ProseNode): void => void ops.push({ kind: 'keep', from, to });
  for (let at = 0; at < head; at += 1) keep(before[at] as ProseNode, after[at] as ProseNode);
  ops.push(...middle(before.slice(head, before.length - tail), after.slice(head, after.length - tail)));
  for (let at = tail; at > 0; at -= 1) keep(before[before.length - at] as ProseNode, after[after.length - at] as ProseNode);
  return ops;
}

/** How many blocks the stretches share from each place on: `table[i * (after.length + 1) + j]` is for `before[i..]` and `after[j..]`. */
function sharedLengths(before: readonly ProseNode[], after: readonly ProseNode[]): (i: number, j: number) => number {
  const width = after.length + 1;
  const table = new Uint32Array((before.length + 1) * width);
  const at = (i: number, j: number): number => table[i * width + j] ?? 0;
  for (let i = before.length - 1; i >= 0; i -= 1) {
    for (let j = after.length - 1; j >= 0; j -= 1) {
      table[i * width + j] = same(before[i] as ProseNode, after[j] as ProseNode) ? at(i + 1, j + 1) + 1 : Math.max(at(i + 1, j), at(i, j + 1));
    }
  }
  return at;
}

/** Two stretches of blocks, and how many blocks they share from a place in each on. */
interface Stretch {
  before: readonly ProseNode[];
  after: readonly ProseNode[];
  shared: (i: number, j: number) => number;
}

/** What the next block of each stretch is to do: stay, go or come, by the longest run the stretches still share. */
function next(stretch: Stretch, i: number, j: number): Op['kind'] {
  const { before, after, shared } = stretch;
  const from = before[i];
  const to = after[j];
  if (!from) return 'add';
  if (!to) return 'drop';
  if (same(from, to)) return 'keep';
  return shared(i + 1, j) >= shared(i, j + 1) ? 'drop' : 'add';
}

/** The longest run of blocks the two stretches share, kept; the rest dropped and added. */
function middle(before: readonly ProseNode[], after: readonly ProseNode[]): Op[] {
  if (!before.length || !after.length || before.length * after.length > MATCH_LIMIT) {
    return [...before.map((from): Op => ({ kind: 'drop', from })), ...after.map((to): Op => ({ kind: 'add', to }))];
  }
  const stretch: Stretch = { before, after, shared: sharedLengths(before, after) };
  const ops: Op[] = [];
  let i = 0;
  let j = 0;
  while (i < before.length || j < after.length) {
    const kind = next(stretch, i, j);
    const from = before[i] as ProseNode;
    const to = after[j] as ProseNode;
    if (kind === 'keep') ops.push({ kind, from, to });
    else if (kind === 'drop') ops.push({ kind, from });
    else ops.push({ kind, to });
    i += kind === 'add' ? 0 : 1;
    j += kind === 'drop' ? 0 : 1;
  }
  return ops;
}

/** Gives the block at `pos` the names in `attrs`, and changes nothing else of it. */
function nameBlock(tr: Transaction, pos: number, block: ProseNode, attrs: ProseNode['attrs']): void {
  for (const name of NAMES) {
    const next: unknown = attrs[name] ?? null;
    if ((block.attrs[name] ?? null) !== next) tr.setNodeAttribute(pos, name, next);
  }
}

/**
 * Edits `tr` so that its document becomes `next`: blocks that only moved their place in the engine's numbering keep their
 * place in the editor and take the engine's id, blocks that came are inserted, and blocks that went are deleted.
 */
export function blockwise(tr: Transaction, doc: ProseNode, next: ProseNode): Transaction {
  let pos = 0;
  for (const op of operations(children(doc), children(next))) {
    if (op.kind === 'keep') {
      nameBlock(tr, pos, op.from, op.to.attrs);
      pos += op.from.nodeSize;
    } else if (op.kind === 'drop') {
      tr.delete(pos, pos + op.from.nodeSize);
    } else {
      tr.insert(pos, op.to);
      pos += op.to.nodeSize;
    }
  }
  return tr;
}

/**
 * Edits `tr` so that its blocks are called as in `file`, what the engine holds now, and still say what they say: each takes the
 * name of the one that says the same, or of the one of its kind it stands in the place of. One the file has no name for gets a new
 * one, as its own may be another block's there.
 */
export function renamed(tr: Transaction, doc: ProseNode, file: ProseNode, newId: () => string): Transaction {
  let pos = 0;
  let mine: { pos: number; block: ProseNode }[] = [];
  let theirs: ProseNode[] = [];
  const settle = (): void => {
    for (const { pos: at, block } of mine) {
      const place = theirs.findIndex((other) => other.type === block.type && block.type.name !== FIXED);
      const [other] = place < 0 ? [] : theirs.splice(place, 1);
      nameBlock(tr, at, block, other?.attrs ?? { [BLOCK_ID]: newId() });
    }
    mine = [];
    theirs = [];
  };
  for (const op of operations(children(doc), children(file))) {
    if (op.kind === 'add') {
      theirs.push(op.to);
      continue;
    }
    if (op.kind === 'drop') mine.push({ pos, block: op.from });
    else {
      settle();
      nameBlock(tr, pos, op.from, op.to.attrs);
    }
    pos += op.from.nodeSize;
  }
  settle();
  return tr;
}
