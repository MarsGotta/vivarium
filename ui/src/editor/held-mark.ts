// A stretch of the text drawn as if it were selected, without being it: nothing she types replaces it.
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import { onceWhole } from './half-written';

interface Bounds {
  from: number;
  to: number;
}

export function heldMarkKey(name: string): PluginKey<DecorationSet> {
  return new PluginKey<DecorationSet>(name);
}

/** The mark set through the key's meta: null takes it away, and so does an edit, or a move of the caret when `passing`. */
export function heldMark(key: PluginKey<DecorationSet>, passing: boolean): Plugin<DecorationSet> {
  return new Plugin<DecorationSet>({
    key,
    state: {
      init: () => DecorationSet.empty,
      apply(transaction, old) {
        const bounds = transaction.getMeta(key) as Bounds | null | undefined;
        if (bounds) return DecorationSet.create(transaction.doc, [
          Decoration.inline(bounds.from, bounds.to, { class: 'vv-select' }),
        ]);
        const gone = bounds === null || transaction.docChanged || (passing && transaction.selectionSet);
        return gone ? DecorationSet.empty : old;
      },
    },
    props: { decorations: onceWhole((state) => key.getState(state)) },
  });
}
