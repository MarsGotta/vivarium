// What can be done to the top-level blocks of the editor's document: move a run of them, copy it, take it away.
// Plain functions over ProseMirror's state; every one answers with a single transaction (one step of the undo history)
// or with nothing when the change is not allowed. The ids of the blocks that move stay theirs: the engine writes the
// same bytes for each block, in the new order.
import { closeHistory } from '@tiptap/pm/history';
import { Fragment, type Node as ProseNode } from '@tiptap/pm/model';
import { type EditorState, Selection, TextSelection, type Transaction } from '@tiptap/pm/state';
import { BLOCK_ID, FIXED, PARAGRAPH } from '../rules/writing/blocks';
import { newBlockId } from '../rules/ids';
import { markOf } from '../rules/writing/release';
import { isBreakWithMarker, isSceneBreak, isSceneMarker } from '../rules/writing/scenes';
import { EXPLICIT_FIXED } from './nodes';

/** A run of neighbouring blocks, by position in the document (the first block is 0), both ends included. */
export interface BlockRange {
  from: number;
  to: number;
}

/** A top-level block with where it starts in the document. */
export interface Placed {
  node: ProseNode;
  pos: number;
}

/** The top-level blocks of a document, each with its start. */
export function placed(doc: ProseNode): Placed[] {
  const blocks: Placed[] = [];
  doc.forEach((node, pos) => blocks.push({ node, pos }));
  return blocks;
}

/** Whether a block is read-only: the editor cannot model it, so it can be moved but never copied or taken away. */
export function isFixed(node: ProseNode): boolean {
  return node.type.name === FIXED;
}

/** The marker of the first scene stays the first block of the part: nothing goes above it and it goes nowhere. */
export function isPinned(node: ProseNode, index: number): boolean {
  return index === 0 && isFixed(node) && node.attrs['rule'] !== true && isSceneMarker(String(node.attrs['text'] ?? ''));
}

/** Whether the first block of the document is the marker of the first scene. */
function firstIsPinned(doc: ProseNode): boolean {
  return doc.childCount > 0 && isPinned(doc.child(0), 0);
}

/** The index of the block the selection sits in, or the first one it covers. */
export function currentIndex(state: EditorState): number {
  const { selection, doc } = state;
  return Math.min(selection.$from.index(0), Math.max(0, doc.childCount - 1));
}

/** Whether the block takes no mark, as a scene's marker does, alone or under its row: a mark over it waits for what follows. */
function takesNoMark(node: ProseNode): boolean {
  const text = String(node.attrs['text'] ?? '');
  return isFixed(node) && (node.attrs['rule'] === true ? isBreakWithMarker(text) : isSceneMarker(text));
}

/** Whether the block is a mark line in sight: the one that speaks of a block the editor shows as it is, or past a marker. */
function isMarkLine(node: ProseNode): boolean {
  return isFixed(node) && markOf(String(node.attrs['text'] ?? '')) !== null;
}

/** Whether a mark over the block still waits for another past it. */
function waits(node: ProseNode): boolean {
  return isMarkLine(node) || takesNoMark(node);
}

/** Where the mark lines that speak of the block at `index` are, as the engine reads them. */
function marksOver(doc: ProseNode, index: number): number[] {
  const found: number[] = [];
  if (takesNoMark(doc.child(index))) return found;
  for (let at = index - 1; at >= 0 && waits(doc.child(at)); at -= 1) if (isMarkLine(doc.child(at))) found.unshift(at);
  return found;
}

/** The indexes of the blocks of `range`. */
function indexes(range: BlockRange): number[] {
  return Array.from({ length: range.to - range.from + 1 }, (_, at) => range.from + at);
}

/** The mark lines outside `range` that speak of its blocks: they go where those go. */
function marksAbove(doc: ProseNode, range: BlockRange): number[] {
  const found = new Set(indexes(range).flatMap((index) => marksOver(doc, index)));
  return [...found].filter((at) => at < range.from).sort((a, b) => a - b);
}

/** The place before the block above the range. The mark lines over the range go with it, so they are not that block. */
export function placeAbove(doc: ProseNode, range: BlockRange): number {
  const own = new Set(marksAbove(doc, range));
  let to = range.from - 1;
  while (own.has(to)) to -= 1;
  return to;
}

/**
 * The place before block `to`, or the nearest one past it, the way the blocks go, that parts no mark from its block. The marks
 * in `leaving` go with those blocks, and are parted from nothing.
 */
function clearOfMarks(doc: ProseNode, to: number, down: boolean, leaving: ReadonlySet<number>): number {
  let subject = to;
  while (subject < doc.childCount && waits(doc.child(subject))) subject += 1;
  if (subject === doc.childCount) return to;
  const first = marksOver(doc, subject).find((at) => !leaving.has(at));
  if (first === undefined || first >= to) return to;
  return down ? subject + 1 : first;
}

/** Takes the blocks at `gone`, which are in the order of the text, out of `tr`. */
function deleteBlocks(tr: Transaction, blocks: readonly Placed[], gone: readonly number[]): void {
  // From the end, so that no delete moves where the next one is.
  for (const at of [...gone].reverse()) tr.delete(blocks[at]!.pos, blocks[at]!.pos + blocks[at]!.node.nodeSize);
}

/** Takes the blocks of `range` out of `tr`, each with the mark lines that speak of it. */
export function dropBlocks(tr: Transaction, doc: ProseNode, range: BlockRange): void {
  deleteBlocks(tr, placed(doc), [...marksAbove(doc, range), ...indexes(range)]);
}

/** The place a block goes to when it is dropped before block `to` (`to` may be the count: after the last one); null when that is no move. */
export function dropIndex(doc: ProseNode, range: BlockRange, to: number): number | null {
  if (to >= range.from && to <= range.to + 1) return null;
  if (to < 0 || to > doc.childCount) return null;
  if (to === 0 && firstIsPinned(doc)) return null;
  for (let at = range.from; at <= range.to; at += 1) if (isPinned(doc.child(at), at)) return null;
  const moved = [...marksAbove(doc, range), ...indexes(range)];
  if (moved.every((at) => takesNoMark(doc.child(at)))) return to;
  return clearOfMarks(doc, to, to > range.from, new Set(moved));
}

/** Where the blocks of `range` are after they went before block `to` of the old document. */
export function rangeAfterMove(doc: ProseNode, range: BlockRange, to: number): BlockRange {
  const target = dropIndex(doc, range, to) ?? range.from;
  const above = marksAbove(doc, range);
  const count = range.to - range.from + 1;
  const passed = target > range.to ? above.length + count : above.filter((at) => at < target).length;
  const from = target - passed + above.length;
  return { from, to: from + count - 1 };
}

/** Where the caret was in the blocks of `range`, as a distance from their start; null when it was elsewhere. */
function caretIn(state: EditorState, start: number, end: number): number | null {
  const { from } = state.selection;
  return from >= start && from <= end ? from - start : null;
}

/**
 * Moves the blocks of `range`, with their marks, before block `to` (the count puts them last), keeping the caret where it was
 * in them.
 */
export function moveBlocks(state: EditorState, range: BlockRange, to: number): Transaction | null {
  const { doc } = state;
  const target = dropIndex(doc, range, to);
  const blocks = placed(doc);
  const first = blocks[range.from];
  const last = blocks[range.to];
  if (target === null || !first || !last) return null;
  const moved = [...marksAbove(doc, range), ...indexes(range)];
  if (moved.length === doc.childCount) return null;
  const content = Fragment.fromArray(moved.map((index) => doc.child(index)));
  const gone = moved.reduce((size, index) => (index < target ? size + doc.child(index).nodeSize : size), 0);
  const at = (blocks[target]?.pos ?? doc.content.size) - gone;
  const tr = closeHistory(state.tr);
  deleteBlocks(tr, blocks, moved);
  tr.insert(at, content);
  if (tr.doc.eq(doc)) return null;
  const end = last.pos + last.node.nodeSize;
  const caret = caretIn(state, first.pos, end);
  if (caret !== null) tr.setSelection(Selection.near(tr.doc.resolve(at + content.size - (end - first.pos) + caret)));
  return tr.scrollIntoView();
}

/** A copy of a block with an id of its own. */
function copyOf(node: ProseNode): ProseNode {
  // A scene break carries its scene's marker on the next line: the copy is the rule alone, never a second scene with the same id.
  const text = isFixed(node) && node.attrs['rule'] === true ? { text: String(node.attrs['text'] ?? '').split(/\r?\n/)[0] } : {};
  return node.type.create({ ...node.attrs, ...text, [BLOCK_ID]: newBlockId() }, node.content, node.marks);
}

/** The copies of the blocks at `found`. A row's copy has no marker and takes a mark: it goes above those that waited past it. */
function copiesOf(doc: ProseNode, found: readonly number[]): ProseNode[] {
  const copies: ProseNode[] = [];
  for (const index of found) {
    const node = doc.child(index);
    let at = copies.length;
    if (isRow(node) && takesNoMark(node)) {
      for (let above = at - 1; above >= 0 && waits(copies[above]!); above -= 1) if (isMarkLine(copies[above]!)) at = above;
    }
    copies.splice(at, 0, copyOf(node));
  }
  return copies;
}

/** Whether a block is a row across the text: asterisks, dashes or underscores. */
export function isRow(node: ProseNode): boolean {
  return isFixed(node) && node.attrs['rule'] === true;
}

/**
 * Whether the block at `at` is a row that changes scene, as the engine reads it: asterisks, or any row with a scene's marker on its
 * next line or in the block after it. That one goes only by joining its two scenes; any other row is deleted like a block.
 */
export function changesSceneAt(doc: ProseNode, at: number): boolean {
  const node = doc.child(at);
  if (!isRow(node)) return false;
  if (isSceneBreak(String(node.attrs['text'] ?? ''))) return true;
  const next = at + 1 < doc.childCount ? doc.child(at + 1) : null;
  return next !== null && isFixed(next) && !isRow(next) && isSceneMarker(String(next.attrs['text'] ?? ''));
}

/** Whether any block of the range is a change of scene, which is taken away by joining its two scenes. */
export function hasBreak(doc: ProseNode, range: BlockRange): boolean {
  for (let at = range.from; at <= range.to; at += 1) if (changesSceneAt(doc, at)) return true;
  return false;
}

/** Puts a copy of the blocks of `range`, and of their marks, right after them, or above the mark that waits there. */
export function duplicateBlocks(state: EditorState, range: BlockRange): { tr: Transaction; range: BlockRange } | null {
  // The marker of the first scene is never copied: two scenes with one id.
  for (let at = range.from; at <= range.to; at += 1) if (isPinned(state.doc.child(at), at)) return null;
  const { doc } = state;
  if (!placed(doc)[range.to]) return null;
  const above = marksAbove(doc, range);
  const copies = copiesOf(doc, [...above, ...indexes(range)]);
  // A copy of a row has no marker, so it would take a mark that waits for what follows.
  const after = range.to + 1;
  const place = copies.every(takesNoMark) ? after : clearOfMarks(doc, after, false, new Set());
  const tr = closeHistory(state.tr).insert(placed(doc)[place]?.pos ?? doc.content.size, copies).setMeta(EXPLICIT_FIXED, true);
  // The blocks of the range, without the marks brought from above it: unless the row of the range went over those.
  const from = isMarkLine(copies[0]!) ? place + above.length : place;
  return { tr: tr.scrollIntoView(), range: { from, to: place + copies.length - 1 } };
}

/** Takes the blocks of `range` away, leaving an empty paragraph when nothing else is left; null when one of them cannot go. */
export function removeBlocks(state: EditorState, range: BlockRange): Transaction | null {
  const { doc } = state;
  for (let at = range.from; at <= range.to; at += 1) if (isPinned(doc.child(at), at)) return null;
  const blocks = placed(doc);
  const above = marksAbove(doc, range);
  const first = blocks[above[0] ?? range.from];
  if (!first || !blocks[range.to]) return null;
  const tr = closeHistory(state.tr).setMeta(EXPLICIT_FIXED, true);
  const paragraph = state.schema.nodes[PARAGRAPH];
  if (above.length + range.to - range.from + 1 === doc.childCount && paragraph) {
    tr.replaceWith(0, doc.content.size, paragraph.create({ [BLOCK_ID]: newBlockId() }));
  } else {
    dropBlocks(tr, doc, range);
  }
  const near = Math.min(first.pos, tr.doc.content.size);
  tr.setSelection(Selection.near(tr.doc.resolve(near), first.pos > 0 ? -1 : 1));
  return tr.scrollIntoView();
}

/** Puts an empty paragraph holding «/» after the block, with the caret after the slash, so the «/» menu opens there. */
export function slashBelow(state: EditorState, index: number): Transaction | null {
  const paragraph = state.schema.nodes[PARAGRAPH];
  const blocks = placed(state.doc);
  const block = blocks[index];
  if (!paragraph || !block) return null;
  const tr = closeHistory(state.tr);
  if (block.node.type === paragraph && block.node.content.size === 0) {
    tr.insertText('/', block.pos + 1);
    return tr.setSelection(TextSelection.create(tr.doc, block.pos + 2)).scrollIntoView();
  }
  const at = block.pos + block.node.nodeSize;
  tr.insert(at, paragraph.create({ [BLOCK_ID]: newBlockId() }, state.schema.text('/')));
  return tr.setSelection(TextSelection.create(tr.doc, at + 2)).scrollIntoView();
}
