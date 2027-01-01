// What a root's page draws above or beside its text is left out of the text below. Only the view: the blocks stay in the
// document as they are, so a save writes them back byte for byte, and no edit reaches what is not in sight.
import { type Editor, Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { type EditorState, Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import { type BlockText, shownElsewhere } from '../rules/roots/root-elsewhere';
import { BLOCK_ID, FIXED } from '../rules/writing/blocks';
import { ENGINE_BLOCKS } from './nodes';

const KEY = new PluginKey<ReadonlySet<string>>('vivarium-kept-elsewhere');

function read(node: ProseNode): BlockText {
  const fixed = node.type.name === FIXED;
  const text = fixed ? String(node.attrs['text'] ?? '') : node.textContent;
  return { id: String(node.attrs[BLOCK_ID]), text, heading: node.type.name === 'heading' || (fixed && /^#{1,6}\s/.test(text)) };
}

function hidden(doc: ProseNode, labels: ReadonlySet<string>): ReadonlySet<string> {
  if (!labels.size) return new Set();
  return shownElsewhere(doc.children.map(read), labels);
}

/** Whether every block out of sight is still in the text as it was. */
function untouched(before: ProseNode, after: ProseNode, ids: ReadonlySet<string>): boolean {
  const now = new Map(after.children.map((node) => [String(node.attrs[BLOCK_ID]), node]));
  return before.children.every((node) => {
    const id = String(node.attrs[BLOCK_ID]);
    return !ids.has(id) || now.get(id)?.eq(node) === true;
  });
}

function decorations(state: EditorState): DecorationSet {
  const ids = KEY.getState(state);
  const found: Decoration[] = [];
  state.doc.forEach((node, offset) => {
    if (ids?.has(String(node.attrs[BLOCK_ID]))) found.push(Decoration.node(offset, offset + node.nodeSize, { class: 'vv-elsewhere' }));
  });
  return DecorationSet.create(state.doc, found);
}

export const KeptElsewhereExtension = Extension.create({
  name: 'keptElsewhere',
  addProseMirrorPlugins: () => [
    new Plugin<ReadonlySet<string>>({
      key: KEY,
      state: {
        init: () => new Set(),
        apply: (tr, ids) => {
          const labels = tr.getMeta(KEY) as ReadonlySet<string> | undefined;
          return labels ? hidden(tr.doc, labels) : ids;
        },
      },
      filterTransaction: (tr, state) => {
        const ids = KEY.getState(state);
        return !tr.docChanged || !ids?.size || Boolean(tr.getMeta(ENGINE_BLOCKS)) || untouched(state.doc, tr.doc, ids);
      },
      props: { decorations },
    }),
  ],
});

/**
 * Leaves out of sight the blocks whose facts the page draws elsewhere. When that is all there is, a line is opened before
 * them, so that she still has where to write.
 */
export function showElsewhere(editor: Editor, labels: ReadonlySet<string>): void {
  const { view } = editor;
  view.dispatch(view.state.tr.setMeta(KEY, labels).setMeta('addToHistory', false));
  const ids = KEY.getState(view.state);
  const paragraph = view.state.schema.nodes['paragraph'];
  if (!paragraph || !ids?.size || view.state.doc.children.some((node) => !ids.has(String(node.attrs[BLOCK_ID])))) return;
  view.dispatch(view.state.tr.insert(0, paragraph.create()).setMeta('addToHistory', false).setMeta(ENGINE_BLOCKS, true));
}
