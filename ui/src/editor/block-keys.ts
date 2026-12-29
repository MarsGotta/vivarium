// The keys and the typing shortcuts that belong to blocks: Backspace on a heading, taking a scene break
// away from its neighbours, undo and redo of a scene, and what is typed at the start of a line to make a block.
import { Extension, InputRule } from '@tiptap/core';
import { undoDepth } from '@tiptap/pm/history';
import type { Node as ProseNode, ResolvedPos } from '@tiptap/pm/model';
import { type EditorState, TextSelection } from '@tiptap/pm/state';
import { BLOCK_ID, FIXED, PARAGRAPH } from '../rules/blocks';
import { newBlockId } from '../rules/ids';
import { QUOTE } from '../rules/rich';
import { NOTICE } from './insert-run';

export interface BlockKeysOptions {
  /** Takes away the scene break whose block has this id. */
  removeBreak: (blockId: string) => void;
  /**
   * Undoes, or redoes, a scene the editor's own history knows nothing of; whether there was one. `depth` is how many steps
   * the editor can still undo: a scene is next only when everything typed after it is already undone.
   */
  sceneHistory: (redo: boolean, depth: number) => boolean;
  /** Whether a hyphen that opens a line is written as the dash of a dialogue. */
  dash: () => boolean;
}

type Handler = ConstructorParameters<typeof InputRule>[0]['handler'];

/** Something typed at the start of a line of the text, and what is done with it. */
function atLineStart(find: RegExp, run: (at: Parameters<Handler>[0]) => void): InputRule {
  return new InputRule({
    find,
    handler: (at) => {
      const $from = at.state.doc.resolve(at.range.from);
      if ($from.depth !== 1 || $from.parent.type.name !== PARAGRAPH) return null;
      run(at);
      return undefined;
    },
  });
}

/** A break of the text, with a line under it to go on in. */
function breakLine(text: string, state: EditorState, from: number): void {
  const { nodes } = state.schema;
  const $from = state.doc.resolve(from);
  const rule = nodes[FIXED]!.create({ [BLOCK_ID]: newBlockId(), text, rule: true });
  const start = $from.before(1);
  state.tr.replaceWith(start, $from.after(1), [rule, nodes[PARAGRAPH]!.create({ [BLOCK_ID]: newBlockId() })]);
  state.tr.setSelection(TextSelection.create(state.tr.doc, start + rule.nodeSize + 1));
}

/** The dash of a dialogue: a hyphen before a space or a letter, or one put before words that are there already. */
function dashRule(isOn: () => boolean): InputRule {
  return new InputRule({
    find: /^-( |[^\s-])?$/,
    handler: ({ state, range, match }) => {
      const $from = state.doc.resolve(range.from);
      const typed = match[1] ?? '';
      // The hyphen is already in the line here: alone in it, it waits for what comes next.
      const alone = !typed && $from.parent.content.size <= match[0].length;
      if (!isOn() || $from.parent.type.name !== PARAGRAPH || alone) return null;
      state.tr.insertText(`—${typed.trim()}`, range.from, range.to);
      return undefined;
    },
  });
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
    return { removeBreak: () => undefined, sceneHistory: () => false, dash: () => false };
  },
  addKeyboardShortcuts() {
    const history = (redo: boolean) => () => {
      const { commands, state } = this.editor;
      // What was typed comes back first when a block, or a dash, has just taken its place.
      return (!redo && commands.undoInputRule()) || this.options.sceneHistory(redo, undoDepth(state));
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
      atLineStart(/^(---|\*\*\*|\* \* \*)$/, ({ state, range, match }) => breakLine(match[1]!, state, range.from)),
      atLineStart(/^! $/, ({ range, chain }) => void chain().deleteRange(range).wrapIn(QUOTE, { notice: NOTICE }).run()),
      atLineStart(/^\| $/, ({ range, chain }) => void chain().deleteRange(range).insertTable({ rows: 3, cols: 3, withHeaderRow: true }).run()),
      dashRule(this.options.dash),
    ];
  },
});
