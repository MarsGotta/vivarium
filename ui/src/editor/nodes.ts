// The editor's own pieces: paragraphs that carry the engine's block id, blocks the editor cannot model
// (shown read-only, their bytes kept by the engine), and the plugin that keeps every id unique.
import { Extension, Node } from '@tiptap/core';
import Paragraph from '@tiptap/extension-paragraph';
import type { Node as ProseNode } from '@tiptap/pm/model';
import type { EditorState, Transaction } from '@tiptap/pm/state';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import type { Decoration, NodeView } from '@tiptap/pm/view';
import { BLOCK_ID, FIXED } from '../rules/blocks';
import { newBlockId } from '../rules/ids';
import type { FixedCommentMark } from './comment-marks';
import type { FixedMarks } from './norm-marks';
import type { FixedListenMark } from './listen-marks';

/** A paragraph that remembers which block of the file it came from. */
export const IdentifiedParagraph = Paragraph.extend({
  addAttributes() {
    return { [BLOCK_ID]: { default: null, rendered: false } };
  },
});

/** A block the editor cannot model: a scene break, a heading, a list, a footnote… Read-only, never rewritten. */
export const FixedBlock = Node.create({
  name: FIXED,
  group: 'block',
  atom: true,
  selectable: false,
  draggable: false,
  addAttributes() {
    return {
      [BLOCK_ID]: { default: null, rendered: false },
      text: { default: '', rendered: false },
      rule: { default: false, rendered: false },
    };
  },
  parseHTML() {
    return [];
  },
  renderHTML({ node }) {
    if (node.attrs['rule'] === true) return ['hr', { class: 'vv-fixed vv-rule' }];
    return ['div', { class: 'vv-fixed' }, String(node.attrs['text'])];
  },
  addNodeView() {
    return ({ node, decorations }) => new FixedBlockView(node, decorations);
  },
});

/** Draws a read-only block, underlining only the stretches a norm slip marks, never the whole block. */
class FixedBlockView implements NodeView {
  readonly dom: HTMLElement;
  private node: ProseNode;

  constructor(node: ProseNode, decorations: readonly Decoration[]) {
    this.node = node;
    this.dom = document.createElement(node.attrs['rule'] === true ? 'hr' : 'div');
    this.render(node, decorations);
  }

  update(node: ProseNode, decorations: readonly Decoration[]): boolean {
    if (node.type !== this.node.type) return false;
    this.node = node;
    this.render(node, decorations);
    return true;
  }

  private render(node: ProseNode, decorations: readonly Decoration[]): void {
    if (node.attrs['rule'] === true) {
      this.dom.className = 'vv-fixed vv-rule';
      return;
    }
    this.dom.className = 'vv-fixed';
    const text = String(node.attrs['text'] ?? '');
    this.dom.textContent = '';
    const marks = markedRanges(decorations);
    const edges = [...new Set([0, text.length, ...marks.flatMap(({ from, to }) => [from, to])])].sort((a, b) => a - b);
    for (let index = 1; index < edges.length; index += 1) {
      const from = edges[index - 1];
      const to = edges[index];
      const covering = marks.filter((mark) => from >= mark.from && to <= mark.to);
      if (covering.length) {
        const span = document.createElement('span');
        span.className = covering.map((mark) => mark.className).join(' ');
        const commentId = covering.find((mark) => mark.commentId)?.commentId;
        if (commentId) span.dataset['commentId'] = commentId;
        span.textContent = text.slice(from, to);
        this.dom.append(span);
      } else {
        this.dom.append(text.slice(from, to));
      }
    }
  }

  ignoreMutation(): boolean {
    return true;
  }
}

/** Inline ranges carried by the read-only block's node decorations. */
function markedRanges(decorations: readonly Decoration[]): (FixedListenMark & { commentId?: string })[] {
  return decorations.flatMap((deco) => {
    const { marks, listen, comment } = deco.spec as Partial<FixedMarks & { listen: FixedListenMark[]; comment: FixedCommentMark }>;
    return [
      ...(marks ?? []).map(([from, to]) => ({ from, to, className: 'vv-spell' })),
      ...(listen ?? []),
      ...(comment ? [comment] : []),
    ];
  });
}

const IDS_KEY = new PluginKey('vivarium-block-ids');
const FIXED_KEY = new PluginKey('vivarium-fixed-blocks');

/** The ids of the fixed blocks of a document, in order. */
function fixedIds(doc: ProseNode): string[] {
  const ids: string[] = [];
  doc.forEach((node) => {
    if (node.type.name === FIXED) ids.push(String(node.attrs[BLOCK_ID]));
  });
  return ids;
}

function withUniqueIds(state: EditorState): Transaction | null {
  const seen = new Set<string>();
  const fixes: { offset: number; id: string }[] = [];
  state.doc.forEach((node, offset) => {
    const id: unknown = node.attrs[BLOCK_ID];
    if (typeof id === 'string' && id.length > 0 && !seen.has(id)) {
      seen.add(id);
      return;
    }
    const fresh = newBlockId();
    seen.add(fresh);
    fixes.push({ offset, id: fresh });
  });
  if (fixes.length === 0) return null;
  const fix = state.tr;
  for (const { offset, id } of fixes) fix.setNodeAttribute(offset, BLOCK_ID, id);
  // The id is bookkeeping: it is not an edit, it stays out of the undo history and moves no selection.
  return fix.setMeta('addToHistory', false);
}

/** Gives every block an id that is unique in the document: a paragraph split with Enter gets a fresh one. */
export const UniqueBlockIds = Extension.create({
  name: 'uniqueBlockIds',
  addProseMirrorPlugins() {
    return [
      new Plugin({
        key: IDS_KEY,
        appendTransaction: (transactions, _before, state) => (transactions.some((tr) => tr.docChanged) ? withUniqueIds(state) : null),
      }),
    ];
  },
});

/**
 * A block the editor cannot model is read-only: typing inside it is already impossible, and this keeps
 * a selection that runs over it (dragged across, replaced by a keystroke, cut, or cleared with select
 * all) from taking it away. A change that would remove or add one is not made at all.
 */
export const KeepFixedBlocks = Extension.create({
  name: 'keepFixedBlocks',
  addProseMirrorPlugins() {
    return [
      new Plugin({
        key: FIXED_KEY,
        filterTransaction: (transaction, state) => {
          if (!transaction.docChanged) return true;
          const before = fixedIds(state.doc);
          const after = fixedIds(transaction.doc);
          return before.length === after.length && before.every((id, at) => id === after[at]);
        },
      }),
    ];
  },
});
