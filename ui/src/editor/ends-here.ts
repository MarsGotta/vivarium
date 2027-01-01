// What ends a paragraph written in its place (ComoSeUsa, «Escribir en su sitio»): ↵ does, as in a field, and ⇧↵ is then its new
// line. Where lines are what is written, ↵ is the next one, as in any text, and ⌘↵ ends.
import { Extension } from '@tiptap/core';
import type { EditorState } from '@tiptap/pm/state';
import { BULLET_LIST, CODE_BLOCK, DETAILS, ORDERED_LIST, TABLE, TASK_LIST, VERSE } from '../rules/writing/rich';

const LINES: ReadonlySet<string> = new Set([BULLET_LIST, ORDERED_LIST, TASK_LIST, TABLE, CODE_BLOCK, DETAILS, VERSE]);

/** Whether the caret stands where lines are what is written: a list, a table, code, a stanza or a folded text. */
export function inLines({ selection: { $from } }: EditorState): boolean {
  for (let depth = $from.depth; depth > 0; depth -= 1) if (LINES.has($from.node(depth).type.name)) return true;
  return false;
}

export const EndsHere = Extension.create<{ ends: () => void }>({
  name: 'endsHere',
  priority: 1000,
  addKeyboardShortcuts() {
    const end = (): boolean => {
      this.options.ends();
      return true;
    };
    return {
      Enter: ({ editor }) => !inLines(editor.state) && end(),
      'Shift-Enter': ({ editor }) => !inLines(editor.state) && editor.commands.splitBlock(),
      'Mod-Enter': end,
    };
  },
});
