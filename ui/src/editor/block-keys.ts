// The keys and the typing shortcuts that belong to blocks: Backspace on a heading, taking a row or a scene break
// away from its neighbours, undo and redo of a scene, and what is typed at the start of a line to make a block.
import { Extension, InputRule } from '@tiptap/core';
import { closeHistory, undoDepth } from '@tiptap/pm/history';
import type { ResolvedPos } from '@tiptap/pm/model';
import { type EditorState, TextSelection } from '@tiptap/pm/state';
import type { EditorView } from '@tiptap/pm/view';
import { BLOCK_ID, FIXED, PARAGRAPH } from '../rules/writing/blocks';
import { newBlockId } from '../rules/ids';
import { QUOTE } from '../rules/writing/rich';
import { changesSceneAt, dropBlocks, isRow } from './block-ops';
import { NOTICE } from './insert-run';
import { EXPLICIT_FIXED } from './nodes';

export interface BlockKeysOptions {
  /** Takes away the change of scene whose block has this id; false where no scenes are joined, and the row goes as any other. */
  removeBreak: (blockId: string) => boolean;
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

/** Which top-level block is next to the one that holds the cursor, when the cursor is at that block's edge. */
function neighbour(pos: ResolvedPos, edge: 'start' | 'end'): number | null {
  if (pos.depth !== 1 || pos.parent.type.name !== PARAGRAPH) return null;
  if (edge === 'start' ? pos.parentOffset !== 0 : pos.parentOffset !== pos.parent.content.size) return null;
  const at = pos.index(0) + (edge === 'start' ? -1 : 1);
  return at >= 0 && at < pos.node(0).childCount ? at : null;
}

/**
 * Takes away the row next to the cursor, leaving the cursor where it is: a change of scene by joining its two scenes where the text
 * has scenes, any other row as it is. False when there is no row there.
 */
function removeRow(view: EditorView, edge: 'start' | 'end', removeBreak: (blockId: string) => boolean): boolean {
  const { doc, selection, tr } = view.state;
  const at = selection.empty ? neighbour(selection.$from, edge) : null;
  const node = at === null ? null : doc.child(at);
  if (at === null || !node || !isRow(node)) return false;
  if (changesSceneAt(doc, at) && removeBreak(String(node.attrs[BLOCK_ID]))) return true;
  const removal = closeHistory(tr).setMeta(EXPLICIT_FIXED, true);
  dropBlocks(removal, doc, { from: at, to: at });
  view.dispatch(removal);
  return true;
}

export const BlockKeys = Extension.create<BlockKeysOptions>({
  name: 'blockKeys',
  priority: 1000,
  addOptions() {
    return { removeBreak: () => false, sceneHistory: () => false, dash: () => false };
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
        return removeRow(editor.view, 'start', this.options.removeBreak);
      },
      Delete: ({ editor }) => removeRow(editor.view, 'end', this.options.removeBreak),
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
