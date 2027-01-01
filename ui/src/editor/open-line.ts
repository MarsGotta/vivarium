// A line of its own for a block chosen outside the text: the empty one the caret is on, or a new one after its block.
import type { Editor } from '@tiptap/core';
import { TextSelection } from '@tiptap/pm/state';
import { BLOCK_ID, PARAGRAPH } from '../rules/writing/blocks';
import { newBlockId } from '../rules/ids';

export function openLine(editor: Editor): void {
  const { state, view } = editor;
  const { $from } = state.selection;
  const block = $from.depth ? $from.node(1) : null;
  if (!block || (block.type.name === PARAGRAPH && block.content.size === 0)) return;
  const at = $from.after(1);
  const tr = state.tr.insert(at, state.schema.nodes[PARAGRAPH]!.create({ [BLOCK_ID]: newBlockId() }));
  view.dispatch(tr.setSelection(TextSelection.create(tr.doc, at + 1)));
}
