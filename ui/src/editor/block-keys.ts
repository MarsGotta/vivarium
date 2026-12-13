// The keys and the typing shortcuts that belong to blocks: Backspace on a heading, taking a scene break
// away from its neighbours, undo and redo of a scene, and `---` for a rule.
import { Extension, InputRule } from '@tiptap/core';
import { undoDepth } from '@tiptap/pm/history';
import type { Node as ProseNode, ResolvedPos } from '@tiptap/pm/model';
import { TextSelection } from '@tiptap/pm/state';
import { BLOCK_ID, FIXED, PARAGRAPH } from '../rules/blocks';
import { newBlockId } from '../rules/ids';

export interface BlockKeysOptions {
  /** Takes away the scene break whose block has this id. */
  removeBreak: (blockId: string) => void;
  /**
   * Undoes, or redoes, a scene the editor's own history knows nothing of; whether there was one. `depth` is how many steps
   * the editor can still undo: a scene is next only when everything typed after it is already undone.
   */
  sceneHistory: (redo: boolean, depth: number) => boolean;
}

function isBreak(node: ProseNode | null | undefined): node is ProseNode {
  return node?.type.name === FIXED && node.attrs['rule'] === true;
}

/** The top-level blocks next to the one that holds the cursor, when the cursor is at that block's edge. */
function neighbour(pos: ResolvedPos, edge: 'start' | 'end'): ProseNode | null {
  if (pos.depth !== 1 || pos.parent.type.name !== PARAGRAPH) return null;
  if (edge === 'start' ? pos.parentOffset !== 0 : pos.parentOffset !== pos.parent.content.size) return null;
  const doc = pos.node(0);
  const at = pos.index(0) + (edge === 'start' ? -1 : 1);
  return at >= 0 && at < doc.childCount ? doc.child(at) : null;
}

export const BlockKeys = Extension.create<BlockKeysOptions>({
  name: 'blockKeys',
  priority: 1000,
  addOptions() {
    return { removeBreak: () => undefined, sceneHistory: () => false };
  },
  addKeyboardShortcuts() {
    const history = (redo: boolean) => () => {
      const { state } = this.editor;
      return this.options.sceneHistory(redo, undoDepth(state));
    };
    return {
      Backspace: ({ editor }) => {
        const { selection } = editor.state;
        if (!selection.empty || selection.$from.parentOffset !== 0) return false;
        if (selection.$from.parent.type.name === 'heading') return editor.commands.setParagraph();
        const before = neighbour(selection.$from, 'start');
        if (!isBreak(before)) return false;
        this.options.removeBreak(String(before.attrs[BLOCK_ID]));
        return true;
      },
      Delete: ({ editor }) => {
        const { selection } = editor.state;
        const after = selection.empty ? neighbour(selection.$from, 'end') : null;
        if (!isBreak(after)) return false;
        this.options.removeBreak(String(after.attrs[BLOCK_ID]));
        return true;
      },
      'Mod-z': history(false),
      'Mod-Shift-z': history(true),
      'Mod-Z': history(true),
      'Mod-y': history(true),
    };
  },
  addInputRules() {
    return [
      new InputRule({
        find: /^---$/,
        handler: ({ state, range }) => {
          const $from = state.doc.resolve(range.from);
          if ($from.depth !== 1 || $from.parent.type.name !== PARAGRAPH) return null;
          const { nodes } = state.schema;
          const rule = nodes[FIXED]?.create({ [BLOCK_ID]: newBlockId(), text: '---', rule: true });
          const next = nodes[PARAGRAPH]?.create({ [BLOCK_ID]: newBlockId() });
          if (!rule || !next) return null;
          const start = $from.before(1);
          state.tr.replaceWith(start, $from.after(1), [rule, next]);
          state.tr.setSelection(TextSelection.create(state.tr.doc, start + rule.nodeSize + 1));
          return undefined;
        },
      }),
    ];
  },
});
