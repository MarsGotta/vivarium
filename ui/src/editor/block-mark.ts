// The attribute that carries the mark of a block, in every editor, so that no save ever loses it. It goes with the block when the
// block is copied or becomes another kind: what the author kept for herself does not go out because it changed shape.
import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { Plugin, type Transaction } from '@tiptap/pm/state';
import { BLOCK_ID } from '../rules/writing/blocks';
import { MARK, MARK_ID } from '../rules/writing/release';
import { ENGINE_BLOCKS } from './nodes';

const TYPES = ['paragraph', 'heading', 'bulletList', 'orderedList', 'taskList', 'blockquote', 'codeBlock', 'table', 'details', 'drawnBlock', 'mediaBlock', 'verseBlock'];

/** The blocks of the old text whose mark the new one left behind: they became another kind, or were joined to another block. */
function carry(tr: Transaction, before: ProseNode, changes: readonly Transaction[]): void {
  before.forEach((old, pos) => {
    const mark = old.attrs[MARK] as string | null;
    if (!mark) return;
    let at = pos + 1;
    for (const change of changes) {
      const moved = change.mapping.mapResult(at, 1);
      if (moved.deletedAcross) return;
      at = moved.pos;
    }
    const top = tr.doc.resolve(Math.min(at, tr.doc.content.size));
    if (top.depth === 0) return;
    const node = top.node(1);
    const changed = node.type !== old.type;
    const joined = mark === 'only-me' && node.attrs[BLOCK_ID] !== old.attrs[BLOCK_ID];
    if (node.attrs[MARK] || (!changed && !joined) || !TYPES.includes(node.type.name)) return;
    tr.setNodeMarkup(top.before(1), undefined, { ...node.attrs, [MARK]: mark, [MARK_ID]: old.attrs[MARK_ID] });
  });
}

export const BlockMarks = Extension.create({
  name: 'blockMarks',
  addGlobalAttributes() {
    return [{
      types: TYPES,
      attributes: {
        [MARK]: {
          default: null,
          parseHTML: (element) => element.getAttribute('data-vv-mark'),
          renderHTML: (attrs) => (attrs[MARK] ? { 'data-vv-mark': attrs[MARK] as string } : {}),
        },
        [MARK_ID]: { default: null, rendered: false },
      },
    }];
  },
  addProseMirrorPlugins() {
    return [new Plugin({
      appendTransaction(changes, before, after) {
        const own = changes.filter((change) => change.docChanged && !change.getMeta(ENGINE_BLOCKS) && !change.getMeta('history$'));
        if (own.length === 0) return null;
        const tr = after.tr;
        carry(tr, before.doc, changes);
        return tr.docChanged ? tr : null;
      },
    })];
  },
});
