// The editor's own pieces: paragraphs that carry the engine's block id, blocks the editor cannot model
// (shown read-only, their bytes kept by the engine), and the plugin that keeps every id unique.
import { Extension, Node } from '@tiptap/core';
import Paragraph from '@tiptap/extension-paragraph';
import type { EditorState, Transaction } from '@tiptap/pm/state';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { BLOCK_ID, FIXED } from '../rules/blocks';
import { newBlockId } from '../rules/ids';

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
});

const IDS_KEY = new PluginKey('vivarium-block-ids');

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
