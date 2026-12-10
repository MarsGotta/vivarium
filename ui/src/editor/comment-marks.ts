import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { Plugin, PluginKey, type Transaction } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import type { CommentCard, CommentPlacement, CommentRange } from '../engine/bindings';
import { textOffset, textPosition } from '../engine/offsets';
import { BLOCK_ID } from '../rules/blocks';

export interface Anchor {
  id: string;
  quote: string;
  range: { from: number; to: number } | null;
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
        decorations: (state) => {
          const marks = COMMENT_KEY.getState(state);
          if (!marks) return DecorationSet.empty;
          return DecorationSet.create(state.doc, marks.anchors.flatMap(({ id, range }) => range ? [
            Decoration.inline(range.from, range.to, {
              class: id === marks.active ? 'vv-leaf vv-leaf-on' : 'vv-leaf',
              'data-comment-id': id,
            }),
          ] : []));
        },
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
  const range = from < to && quoteIn(tr.doc, from, to) === anchor.quote ? { from, to } : null;
  return { ...anchor, range };
}

function quoteIn(doc: ProseNode, from: number, to: number): string {
  return doc.textBetween(from, to, '\n\n', '\0');
}

export function readAnchors(doc: ProseNode, cards: readonly CommentCard[]): Anchor[] {
  return cards.filter(({ comment }) => comment.status === 'open').map(({ comment, ranges }) => {
    const first = ranges[0];
    const last = ranges.at(-1);
    const from = first ? positionOf(doc, first.blockId, first.start) : null;
    const to = last ? positionOf(doc, last.blockId, last.end) : null;
    const range = from !== null && to !== null && from < to && quoteIn(doc, from, to) === comment.quote ? { from, to } : null;
    return { id: comment.id, quote: comment.quote, range };
  });
}

export function positionOf(doc: ProseNode, id: string, units: number): number | null {
  let position: number | null = null;
  doc.forEach((node, pos) => {
    if (node.isTextblock && node.attrs[BLOCK_ID] === id && units <= node.content.size) position = textPosition(pos, units);
  });
  return position;
}

export function rangesOf(doc: ProseNode, from: number, to: number): CommentRange[] {
  if (from >= to || quoteIn(doc, from, to).includes('\0')) return [];
  const ranges: CommentRange[] = [];
  doc.forEach((node, pos) => {
    const blockId = node.attrs[BLOCK_ID] as string | null;
    if (!node.isTextblock || !blockId) return;
    const start = Math.max(0, textOffset(pos, from));
    const end = Math.min(node.content.size, textOffset(pos, to));
    if (start < end) ranges.push({ blockId, start, end });
  });
  return ranges;
}

export function placementsOf(doc: ProseNode, anchors: readonly Anchor[]): CommentPlacement[] {
  return anchors.map(({ id, range }) => ({ id, ranges: range ? rangesOf(doc, range.from, range.to) : [] }));
}
