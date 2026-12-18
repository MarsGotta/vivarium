// What can be done to the top-level blocks of the editor's document: move a run of them, copy it, take it away.
// Plain functions over ProseMirror's state; every one answers with a single transaction (one step of the undo history)
// or with nothing when the change is not allowed. The ids of the blocks that move stay theirs: the engine writes the
// same bytes for each block, in the new order.
import { closeHistory } from '@tiptap/pm/history';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { type EditorState, Selection, TextSelection, type Transaction } from '@tiptap/pm/state';
import { BLOCK_ID, FIXED, PARAGRAPH } from '../rules/blocks';
import { newBlockId } from '../rules/ids';
import { isSceneMarker } from '../rules/scenes';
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

/** The place a block goes to when it is dropped before block `to` (`to` may be the count: after the last one); null when that is no move. */
export function dropIndex(doc: ProseNode, range: BlockRange, to: number): number | null {
  if (to >= range.from && to <= range.to + 1) return null;
  if (to < 0 || to > doc.childCount) return null;
  if (to === 0 && firstIsPinned(doc)) return null;
  for (let at = range.from; at <= range.to; at += 1) if (isPinned(doc.child(at), at)) return null;
  return to;
}

/** The range after the blocks of `range` went before block `to` of the old document. */
export function rangeAfterMove(range: BlockRange, to: number): BlockRange {
  const count = range.to - range.from + 1;
  const from = to > range.to ? to - count : to;
  return { from, to: from + count - 1 };
}

/** Where the caret was in the blocks of `range`, as a distance from their start; null when it was elsewhere. */
function caretIn(state: EditorState, start: number, end: number): number | null {
  const { from } = state.selection;
  return from >= start && from <= end ? from - start : null;
}

/** Moves the blocks of `range` before block `to` (the count puts them last), keeping the caret where it was in them. */
export function moveBlocks(state: EditorState, range: BlockRange, to: number): Transaction | null {
  const target = dropIndex(state.doc, range, to);
  const blocks = placed(state.doc);
  const first = blocks[range.from];
  const last = blocks[range.to];
  if (target === null || !first || !last) return null;
  const start = first.pos;
  const end = last.pos + last.node.nodeSize;
  const at = blocks[target]?.pos ?? state.doc.content.size;
  const moved = state.doc.content.cut(start, end);
  const tr = closeHistory(state.tr);
  if (at > end) tr.insert(at, moved).delete(start, end);
  else tr.delete(start, end).insert(at, moved);
  const caret = caretIn(state, start, end);
  if (caret !== null) tr.setSelection(Selection.near(tr.doc.resolve((at > end ? at - (end - start) : at) + caret)));
  return tr.scrollIntoView();
}

/** A copy of a block with an id of its own. */
function copyOf(node: ProseNode): ProseNode {
  // A scene break carries its scene's marker on the next line: the copy is the rule alone, never a second scene with the same id.
  const text = isFixed(node) && node.attrs['rule'] === true ? { text: String(node.attrs['text'] ?? '').split(/\r?\n/)[0] } : {};
  return node.type.create({ ...node.attrs, ...text, [BLOCK_ID]: newBlockId() }, node.content, node.marks);
}

/** Whether any block of the range is a scene break, which is taken away by joining its two scenes. */
export function hasBreak(doc: ProseNode, range: BlockRange): boolean {
  for (let at = range.from; at <= range.to; at += 1) if (isBreak(doc.child(at))) return true;
  return false;
}

/** Whether a block is a thematic break. */
export function isBreak(node: ProseNode): boolean {
  return isFixed(node) && node.attrs['rule'] === true;
}

/** Puts a copy of the blocks of `range` right after them. */
export function duplicateBlocks(state: EditorState, range: BlockRange): { tr: Transaction; range: BlockRange } | null {
  // The marker of the first scene is never copied: two scenes with one id.
  for (let at = range.from; at <= range.to; at += 1) if (isPinned(state.doc.child(at), at)) return null;
  const blocks = placed(state.doc);
  const last = blocks[range.to];
  if (!last) return null;
  const copies: ProseNode[] = [];
  for (let at = range.from; at <= range.to; at += 1) copies.push(copyOf(state.doc.child(at)));
  const tr = closeHistory(state.tr).insert(last.pos + last.node.nodeSize, copies).setMeta(EXPLICIT_FIXED, true);
  const count = range.to - range.from + 1;
  return { tr: tr.scrollIntoView(), range: { from: range.to + 1, to: range.to + count } };
}

/** Takes the blocks of `range` away, leaving an empty paragraph when nothing else is left; null when one of them cannot go. */
export function removeBlocks(state: EditorState, range: BlockRange): Transaction | null {
  const { doc } = state;
  for (let at = range.from; at <= range.to; at += 1) if (isPinned(doc.child(at), at)) return null;
  const blocks = placed(doc);
  const first = blocks[range.from];
  const last = blocks[range.to];
  if (!first || !last) return null;
  const tr = closeHistory(state.tr).setMeta(EXPLICIT_FIXED, true);
  const end = last.pos + last.node.nodeSize;
  const paragraph = state.schema.nodes[PARAGRAPH];
  if (range.to - range.from + 1 === doc.childCount && paragraph) {
    tr.replaceWith(first.pos, end, paragraph.create({ [BLOCK_ID]: newBlockId() }));
  } else {
    tr.delete(first.pos, end);
  }
  const near = Math.min(first.pos, tr.doc.content.size);
  tr.setSelection(Selection.near(tr.doc.resolve(near), range.from > 0 ? -1 : 1));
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
