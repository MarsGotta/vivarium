// What the handle can do to the blocks it moves and to the items inside a list or the rows of a table: the same four changes
// (move, copy, take away, where a drop may land) over the siblings of one level. A block's level is the whole document, an item's
// is its list, a row's its table.
import { closeHistory } from '@tiptap/pm/history';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { type EditorState, Selection, type Transaction } from '@tiptap/pm/state';
import { type BlockRange, type Placed, dropIndex, duplicateBlocks, moveBlocks, placed, removeBlocks } from './block-ops';

const LISTS = new Set(['bulletList', 'orderedList', 'taskList']);

/** One level of the text the handle works on. */
export interface Scope {
  /** Whether it is the items of a list or the rows of a table, not the blocks of the text. */
  readonly inside: boolean;
  /** The siblings, each with where it starts in the document. */
  readonly siblings: Placed[];
  /** The first sibling that may be moved up to: the marker of the first scene stays first, a table's header row stays first. */
  readonly floor: number;
  /** Where a sibling dropped before sibling `to` lands; null where it cannot go. */
  drop(range: BlockRange, to: number): number | null;
  move(state: EditorState, range: BlockRange, to: number): Transaction | null;
  duplicate(state: EditorState, range: BlockRange): { tr: Transaction; range: BlockRange } | null;
  remove(state: EditorState, range: BlockRange): Transaction | null;
}

/** The level of the blocks of the text. */
export function blockScope(doc: ProseNode): Scope {
  const siblings = placed(doc);
  const first = doc.firstChild;
  const pinned = first !== null && first.type.name === 'fixedBlock' && first.attrs['rule'] !== true && /^<!--\s*scene:/.test(String(first.attrs['text'] ?? ''));
  return {
    inside: false,
    siblings,
    floor: pinned ? 1 : 0,
    drop: (range, to) => dropIndex(doc, range, to),
    move: moveBlocks,
    duplicate: duplicateBlocks,
    remove: removeBlocks,
  };
}

/** Whether the block has items or rows the handle moves on their own. */
export function hasItems(node: ProseNode): boolean {
  return LISTS.has(node.type.name) || node.type.name === 'table';
}

/** The level of the items of the list, or the body rows of the table, that is block `index`; null for any other block. */
export function itemScope(doc: ProseNode, index: number): Scope | null {
  const block = placed(doc)[index];
  if (!block || !hasItems(block.node)) return null;
  const skip = block.node.type.name === 'table' ? 1 : 0;
  const siblings: Placed[] = [];
  block.node.forEach((node, offset, at) => {
    if (at >= skip) siblings.push({ node, pos: block.pos + 1 + offset });
  });
  const end = block.pos + block.node.nodeSize - 1;
  return {
    inside: true,
    siblings,
    floor: 0,
    drop: (range, to) => (to >= range.from && to <= range.to + 1 ? null : to),
    move: (state, range, to) => moveWithin(state, { siblings, end }, range, to),
    duplicate: (state, range) => duplicateWithin(state, siblings, range),
    remove: (state, range) => removeWithin(state, siblings, range),
  };
}

function bounds(siblings: readonly Placed[], range: BlockRange): { start: number; end: number } | null {
  const first = siblings[range.from];
  const last = siblings[range.to];
  return first && last ? { start: first.pos, end: last.pos + last.node.nodeSize } : null;
}

/** One level the changes are made in: its siblings and where its content ends. */
interface Level {
  siblings: readonly Placed[];
  end: number;
}

function moveWithin(state: EditorState, level: Level, range: BlockRange, to: number): Transaction | null {
  const span = bounds(level.siblings, range);
  if (!span || (to >= range.from && to <= range.to + 1) || to < 0 || to > level.siblings.length) return null;
  const at = level.siblings[to]?.pos ?? level.end;
  const moved = state.doc.slice(span.start, span.end).content;
  const tr = closeHistory(state.tr);
  if (at > span.end) tr.insert(at, moved).delete(span.start, span.end);
  else tr.delete(span.start, span.end).insert(at, moved);
  const landed = at > span.end ? at - (span.end - span.start) : at;
  return keepCaret(tr, state, span, landed).scrollIntoView();
}

/** Puts the caret back at the same place in the item it was in, after the item moved to `landed`. */
function keepCaret(tr: Transaction, state: EditorState, span: { start: number; end: number }, landed: number): Transaction {
  const { from } = state.selection;
  if (from < span.start || from > span.end) return tr;
  return tr.setSelection(Selection.near(tr.doc.resolve(landed + from - span.start)));
}

function duplicateWithin(state: EditorState, siblings: readonly Placed[], range: BlockRange): { tr: Transaction; range: BlockRange } | null {
  const span = bounds(siblings, range);
  if (!span) return null;
  const copies = state.doc.slice(span.start, span.end).content;
  const tr = closeHistory(state.tr).insert(span.end, copies);
  const count = range.to - range.from + 1;
  return { tr: tr.scrollIntoView(), range: { from: range.to + 1, to: range.to + count } };
}

function removeWithin(state: EditorState, siblings: readonly Placed[], range: BlockRange): Transaction | null {
  const span = bounds(siblings, range);
  // The last item of a list, or row of a table, stays: a list or a table with nothing in it is no block.
  if (!span || range.to - range.from + 1 >= siblings.length) return null;
  const tr = closeHistory(state.tr).delete(span.start, span.end);
  const near = Math.min(span.start, tr.doc.content.size);
  tr.setSelection(Selection.near(tr.doc.resolve(near), range.from > 0 ? -1 : 1));
  return tr.scrollIntoView();
}

/** The item or row the caret is in, with the block that holds it; null when the caret is in any other block. */
export function currentItem(state: EditorState): { block: number; item: number } | null {
  const { $from } = state.selection;
  if ($from.depth < 2 || !hasItems($from.node(1))) return null;
  const item = $from.index(1) - ($from.node(1).type.name === 'table' ? 1 : 0);
  return item >= 0 ? { block: $from.index(0), item } : null;
}
