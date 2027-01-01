// Norm slips as the editor draws and fixes them: wavy underlines that are decorations (never marks,
// so the author's text stays clean) and the one undoable transaction that applies a fix. Plain
// TypeScript over ProseMirror; no Angular. The editor neither parses nor serializes Markdown here.
import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { type EditorState, Plugin, PluginKey, type Transaction } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import type { NormPiece, NormSlip } from '../engine/bindings';
import { BLOCK_ID, FIXED } from '../rules/writing/blocks';
import { markedRange } from '../rules/language/norm';
import { hasWords, positionOfOffset, wordsOf } from './block-text';
import type { SpellingTarget } from './spelling-marks';
import { onceWhole } from './half-written';

/** The mark ranges a read-only block's underlines cover, carried on its node decoration. */
export interface FixedMarks {
  marks: [number, number][];
  /** The range of the slip «Uno a uno» is on, which draws apart from the others. */
  current?: [number, number];
}

/** The plugin key the editor uses to replace the underline set wholesale. */
export const NORM_KEY = new PluginKey('vivarium-norm');

/** The underlines: a decoration set replaced when a check or a fix says so, which follows the text while the author types. */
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
            return tr.docChanged ? old.map(tr.mapping, tr.doc) : old;
          },
        },
        props: {
          decorations: onceWhole((state) => NORM_KEY.getState(state)),
        },
      }),
    ];
  },
});

/** How what «Uno a uno» is on draws, apart from the rest. */
const CURRENT = 'vv-leaf vv-leaf-on vv-norm-current';

interface Located {
  node: ProseNode;
  pos: number;
}

/** Where each block id sits in the document. */
export function blocksById(doc: ProseNode): Map<string, Located> {
  const out = new Map<string, Located>();
  doc.descendants((node, pos) => {
    const id = node.attrs[BLOCK_ID];
    if (typeof id === 'string') out.set(id, { node, pos });
    return true;
  });
  return out;
}

/** The wavy underlines for a check's slips: only the slip's own words, in prose and in a read-only
 * block alike. A read-only block cannot carry an inline decoration, so its ranges ride on a node
 * decoration its view draws as underlined spans. */
export function normDecorations(doc: ProseNode, slips: readonly NormSlip[], current: NormSlip | SpellingTarget | null = null): DecorationSet {
  const blocks = blocksById(doc);
  const decos: Decoration[] = [];
  const fixed = new Map<string, FixedMarks>();
  if (current && 'word' in current) decos.push(Decoration.inline(current.from, current.to, { class: CURRENT }));
  for (const slip of slips) {
    const block = blocks.get(slip.blockId);
    if (!block) continue;
    if (block.node.type.name === FIXED) addFixedMark(fixed, block, slip, slip === current);
    else if (hasWords(block.node)) decos.push(...inlineMark(block, slip, slip === current));
  }
  for (const [id, marks] of fixed) {
    const block = blocks.get(id);
    if (block) decos.push(Decoration.node(block.pos, block.pos + block.node.nodeSize, {}, marks));
  }
  return DecorationSet.create(doc, decos);
}

/** The range of a slip in a read-only block joins the ranges its node decoration carries. */
function addFixedMark(fixed: Map<string, FixedMarks>, { node }: Located, slip: NormSlip, current: boolean): void {
  const range = markedRange(slip, String(node.attrs['text'] ?? ''));
  const ranges = fixed.get(slip.blockId) ?? { marks: [] };
  ranges.marks.push(range);
  if (current) ranges.current = range;
  fixed.set(slip.blockId, ranges);
}

/** The underline of a slip in prose, a heading, a list, a quote or a table; the one «Uno a uno» is on draws apart. */
function inlineMark({ node, pos }: Located, slip: NormSlip, current: boolean): Decoration[] {
  const [start, end] = markedRange(slip, wordsOf(node).text);
  const from = positionOfOffset(node, pos, start);
  const to = positionOfOffset(node, pos, end);
  return to > from ? [Decoration.inline(from, to, { class: current ? `vv-norm ${CURRENT}` : 'vv-norm vv-leaf' })] : [];
}

/** One replacement to make in a paragraph, in ProseMirror positions. */
export interface Op {
  from: number;
  to: number;
  text: string;
}

/** The one transaction that fixes every slip: read-only blocks take the new text as an attribute,
 * prose is spliced piece by piece. The caller closes the undo group after dispatching it, so
 * Command-Z brings back exactly the text before the fix. */
export function fixTransaction(state: EditorState, slips: readonly NormSlip[], words: readonly Op[] = []): Transaction {
  const blocks = blocksById(state.doc);
  const { fixed, ops } = collectFix(slips, blocks);
  // A word whose sentence the norm changes at the same place waits for the next check: two changes never cross.
  ops.push(...words.filter((word) => !ops.some((op) => word.from <= op.to && op.from <= word.to)));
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
