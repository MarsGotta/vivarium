// Norm slips as the editor draws and fixes them: wavy underlines that are decorations (never marks,
// so the author's text stays clean) and the one undoable transaction that applies a fix. Plain
// TypeScript over ProseMirror; no Angular. The editor neither parses nor serializes Markdown here.
import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { type EditorState, Plugin, PluginKey, type Transaction } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import type { NormPiece, NormSlip } from '../engine/bindings';
import { BLOCK_ID, FIXED } from '../rules/blocks';
import { hasWords, positionOfOffset, wordsOf } from './block-text';

/** The mark ranges a read-only block's underlines cover, carried on its node decoration. */
export interface FixedMarks {
  marks: [number, number][];
  /** The range of the slip «Uno a uno» is on, which draws apart from the others. */
  current?: [number, number];
}

/** The plugin key the editor uses to replace the underline set wholesale. */
export const NORM_KEY = new PluginKey('vivarium-norm');

/** The underlines: a decoration set replaced when a check or a fix says so, cleared by any edit. */
export const NormMarks = Extension.create({
  name: 'normMarks',
  addProseMirrorPlugins() {
    return [
      new Plugin({
        key: NORM_KEY,
        state: {
          init: () => DecorationSet.empty,
          apply: (tr, old) => {
            const next = tr.getMeta(NORM_KEY) as DecorationSet | undefined;
            if (next !== undefined) return next;
            return tr.docChanged ? DecorationSet.empty : old;
          },
        },
        props: {
          decorations: (state) => NORM_KEY.getState(state),
        },
      }),
    ];
  },
});

interface Located {
  node: ProseNode;
  pos: number;
}

/** Where each block id sits in the document. */
function blocksById(doc: ProseNode): Map<string, Located> {
  const out = new Map<string, Located>();
  doc.descendants((node, pos) => {
    const id = node.attrs[BLOCK_ID];
    if (typeof id === 'string') out.set(id, { node, pos });
    return true;
  });
  return out;
}

/** The wavy underlines for a check's slips: only the slip's own stretch, in prose and in a read-only
 * block alike. A read-only block cannot carry an inline decoration, so its ranges ride on a node
 * decoration its view draws as underlined spans. */
export function normDecorations(doc: ProseNode, slips: readonly NormSlip[], current: number | null = null): DecorationSet {
  const blocks = blocksById(doc);
  const decos: Decoration[] = [];
  const fixed = new Map<string, FixedMarks>();
  for (const [at, slip] of slips.entries()) {
    const block = blocks.get(slip.blockId);
    if (!block) continue;
    if (block.node.type.name === FIXED) addFixedMark(fixed, slip, at === current);
    else if (hasWords(block.node)) decos.push(...inlineMark(block, slip, at === current));
  }
  for (const [id, marks] of fixed) {
    const block = blocks.get(id);
    if (block) decos.push(Decoration.node(block.pos, block.pos + block.node.nodeSize, {}, marks));
  }
  return DecorationSet.create(doc, decos);
}

/** The range of a slip in a read-only block joins the ranges its node decoration carries. */
function addFixedMark(fixed: Map<string, FixedMarks>, slip: NormSlip, current: boolean): void {
  const ranges = fixed.get(slip.blockId) ?? { marks: [] };
  ranges.marks.push([slip.markStart, slip.markEnd]);
  if (current) ranges.current = [slip.markStart, slip.markEnd];
  fixed.set(slip.blockId, ranges);
}

/** The underline of a slip in prose, a heading, a list, a quote or a table; the one «Uno a uno» is on draws apart. */
function inlineMark({ node, pos }: Located, slip: NormSlip, current: boolean): Decoration[] {
  const from = positionOfOffset(node, pos, slip.markStart);
  const to = positionOfOffset(node, pos, slip.markEnd);
  return to > from ? [Decoration.inline(from, to, { class: current ? 'vv-norm vv-leaf vv-leaf-on vv-norm-current' : 'vv-norm vv-leaf' })] : [];
}

/** One replacement to make in a paragraph, in ProseMirror positions. */
interface Op {
  from: number;
  to: number;
  text: string;
}

/** The one transaction that fixes every slip: read-only blocks take the new text as an attribute,
 * prose is spliced piece by piece. The caller closes the undo group after dispatching it, so
 * Command-Z brings back exactly the text before the fix. */
export function fixTransaction(state: EditorState, slips: readonly NormSlip[]): Transaction {
  const blocks = blocksById(state.doc);
  const { fixed, ops } = collectFix(slips, blocks);
  const tr = state.tr;
  applyFixed(tr, fixed, blocks);
  applyOps(tr, ops, state);
  return tr;
}

/** Sorts a fix's pieces into read-only blocks (whole text) and prose splices. */
function collectFix(slips: readonly NormSlip[], blocks: Map<string, Located>): { fixed: Map<string, NormPiece[]>; ops: Op[] } {
  const fixed = new Map<string, NormPiece[]>();
  const ops: Op[] = [];
  for (const slip of slips) {
    const block = blocks.get(slip.blockId);
    if (!block) continue;
    if (block.node.type.name === FIXED) {
      fixed.set(slip.blockId, [...(fixed.get(slip.blockId) ?? []), ...slip.pieces]);
    } else if (hasWords(block.node)) {
      for (const piece of slip.pieces) {
        ops.push({ from: positionOfOffset(block.node, block.pos, piece.start), to: positionOfOffset(block.node, block.pos, piece.end), text: piece.replacement });
      }
    }
  }
  return { fixed, ops };
}

function applyFixed(tr: Transaction, fixed: Map<string, NormPiece[]>, blocks: Map<string, Located>): void {
  for (const [id, pieces] of fixed) {
    const block = blocks.get(id);
    if (block) tr.setNodeAttribute(block.pos, 'text', applyPieces(String(block.node.attrs['text'] ?? ''), pieces));
  }
}

function applyOps(tr: Transaction, ops: Op[], state: EditorState): void {
  for (const op of ops.sort((a, b) => b.from - a.from)) {
    if (op.text) {
      // The replacement keeps the bold/italic of the text it replaces, so a quoted «el Faro» stays
      // italic exactly as the engine's splice keeps the emphasis around it.
      const marks = state.doc.resolve(op.from).nodeAfter?.marks ?? [];
      tr.replaceWith(op.from, op.to, state.schema.text(op.text, marks));
    } else {
      tr.delete(op.from, op.to);
    }
  }
}

/** A text with each piece spliced in, last first so the offsets stay valid. */
function applyPieces(text: string, pieces: readonly NormPiece[]): string {
  let out = text;
  for (const piece of [...pieces].sort((a, b) => b.start - a.start)) {
    out = out.slice(0, piece.start) + piece.replacement + out.slice(piece.end);
  }
  return out;
}

/** What a slip is and what its fix makes of it, in the words around it: «-Esta» and «—Esta». Nothing is changed. */
export function normChange(doc: ProseNode, slip: NormSlip): { before: string; after: string } | null {
  const block = blocksById(doc).get(slip.blockId);
  if (!block) return null;
  const text = block.node.type.name === FIXED ? String(block.node.attrs['text'] ?? '') : wordsOf(block.node).text;
  const starts = [slip.markStart, ...slip.pieces.map((piece) => piece.start)];
  const ends = [slip.markEnd, ...slip.pieces.map((piece) => piece.end)];
  const from = Math.min(...starts);
  let to = Math.max(...ends);
  // A mark that is only a sign takes the word it opens, so that the change reads as words.
  while (to < text.length && !/\s/.test(text.charAt(to))) to += 1;
  const after = applyPieces(text.slice(from, to), slip.pieces.map((piece) => ({ ...piece, start: piece.start - from, end: piece.end - from })));
  return { before: text.slice(from, to), after };
}
