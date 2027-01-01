import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { Plugin, PluginKey, type Transaction } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import type { CommentCard, CommentPlacement, CommentRange } from '../engine/bindings';
import { BLOCK_ID, FIXED } from '../rules/writing/blocks';
import { hasWords, offsetOfPosition, positionOfOffset, wordsOf } from './block-text';
import { onceWhole } from './half-written';

export interface Anchor {
  id: string;
  quote: string;
  range: { from: number; to: number } | null;
  fixed?: CommentRange;
}

export interface FixedCommentMark {
  from: number;
  to: number;
  className: string;
  commentId: string;
}

interface CommentMarksState {
  anchors: Anchor[];
  active: string | null;
}

export const COMMENT_KEY = new PluginKey<CommentMarksState>('vivarium-comments');

export const CommentMarks = Extension.create<{ select: (id: string) => void }>({
  name: 'commentMarks',
  addOptions() {
    return { select: () => undefined };
  },
  addProseMirrorPlugins() {
    return [new Plugin<CommentMarksState>({
      key: COMMENT_KEY,
      state: {
        init: () => ({ anchors: [], active: null }),
        apply: (tr, old) => {
          const next = tr.getMeta(COMMENT_KEY) as CommentMarksState | undefined;
          if (next) return next;
          return tr.docChanged ? { ...old, anchors: old.anchors.map((anchor) => mapAnchor(anchor, tr)) } : old;
        },
      },
      props: {
        decorations: onceWhole((state) => {
          const marks = COMMENT_KEY.getState(state);
          if (!marks) return DecorationSet.empty;
          return DecorationSet.create(state.doc, marks.anchors.flatMap((anchor) => {
            const decoration = drawAnchor(anchor, marks.active);
            return decoration ? [decoration] : [];
          }));
        }),
        handleDOMEvents: {
          click: (_view, event) => {
            const target = event.target;
            if (!(target instanceof Element)) return false;
            const id = target.closest('.vv-leaf')?.getAttribute('data-comment-id');
            if (id) this.options.select(id);
            return false;
          },
        },
      },
    })];
  },
});

export function mapAnchor(anchor: Anchor, tr: Transaction): Anchor {
  if (!anchor.range) return anchor;
  const from = tr.mapping.map(anchor.range.from, 1);
  const to = tr.mapping.map(anchor.range.to, -1);
  if (from >= to) return { ...anchor, range: null };
  const valid = anchor.fixed
    ? fixedQuote(tr.doc.nodeAt(from), anchor.fixed) === anchor.quote
    : quoteIn(tr.doc, from, to) === anchor.quote;
  const range = valid ? { from, to } : null;
  return { ...anchor, range };
}

/** What a range of the document says in the words the engine keeps a comment's quote in: blocks apart by a blank line, the texts of a list, a quote or a table by a line break, and a barrier for what is not prose. */
export function quoteIn(doc: ProseNode, from: number, to: number): string {
  const parts: string[] = [];
  doc.forEach((node, pos) => {
    if (pos + node.nodeSize <= from || pos >= to) return;
    if (!hasWords(node)) {
      parts.push('\0');
      return;
    }
    const span = clip(node, pos, from, to);
    if (span) parts.push(wordsOf(node).text.slice(span.start, span.end));
  });
  return parts.join('\n\n');
}

/** The part of a block's words a range of the document covers, when it covers any. */
function clip(node: ProseNode, pos: number, from: number, to: number): { start: number; end: number } | null {
  const start = offsetOfPosition(node, pos, from, 'start');
  const end = offsetOfPosition(node, pos, to, 'end');
  return start < end ? { start, end } : null;
}

export function readAnchors(doc: ProseNode, cards: readonly CommentCard[]): Anchor[] {
  const fixed = new Map<string, { node: ProseNode; pos: number }>();
  doc.forEach((node, pos) => {
    if (node.type.name === FIXED) fixed.set(String(node.attrs[BLOCK_ID]), { node, pos });
  });
  return cards.filter(({ comment }) => comment.status === 'open').map(({ comment, ranges }) => {
    const first = ranges[0];
    const last = ranges.at(-1);
    const block = first && first === last ? fixed.get(first.blockId) : undefined;
    if (block && fixedQuote(block.node, first) === comment.quote) {
      return { id: comment.id, quote: comment.quote, fixed: first, range: { from: block.pos, to: block.pos + block.node.nodeSize } };
    }
    return { id: comment.id, quote: comment.quote, range: proseRange(doc, first, last, comment.quote) };
  });
}

function proseRange(doc: ProseNode, first: CommentRange | undefined, last: CommentRange | undefined, quote: string): Anchor['range'] {
  if (!first || !last) return null;
  const from = positionOf(doc, first.blockId, first.start);
  const to = positionOf(doc, last.blockId, last.end);
  return from !== null && to !== null && from < to && quoteIn(doc, from, to) === quote ? { from, to } : null;
}

function fixedQuote(node: ProseNode | null, range: CommentRange): string | undefined {
  if (node?.type.name !== FIXED || node.attrs[BLOCK_ID] !== range.blockId) return undefined;
  return String(node.attrs['text']).slice(range.start, range.end);
}

function drawAnchor({ id, range, fixed }: Anchor, active: string | null): Decoration | null {
  if (!range) return null;
  const className = id === active ? 'vv-leaf vv-leaf-on' : 'vv-leaf';
  if (fixed) {
    const comment = { from: fixed.start, to: fixed.end, className, commentId: id } satisfies FixedCommentMark;
    return Decoration.node(range.from, range.to, {}, { comment });
  }
  return Decoration.inline(range.from, range.to, { class: className, 'data-comment-id': id });
}

/** Where an offset of a block's words stands in the document: a paragraph or heading's own text, or a list, quote or table's texts one after the other. */
export function positionOf(doc: ProseNode, id: string, units: number): number | null {
  let position: number | null = null;
  doc.forEach((node, pos) => {
    if (hasWords(node) && node.attrs[BLOCK_ID] === id && units <= wordsOf(node).text.length) position = positionOfOffset(node, pos, units);
  });
  return position;
}

export function rangesOf(doc: ProseNode, from: number, to: number): CommentRange[] {
  if (from >= to || quoteIn(doc, from, to).includes('\0')) return [];
  const ranges: CommentRange[] = [];
  doc.forEach((node, pos) => {
    const blockId = node.attrs[BLOCK_ID] as string | null;
    if (!hasWords(node) || !blockId) return;
    const span = clip(node, pos, from, to);
    if (span) ranges.push({ blockId, ...span });
  });
  return ranges;
}

export function placementsOf(doc: ProseNode, anchors: readonly Anchor[]): CommentPlacement[] {
  return anchors.map(({ id, range, fixed }) => ({ id, ranges: range ? fixed ? [fixed] : rangesOf(doc, range.from, range.to) : [] }));
}
