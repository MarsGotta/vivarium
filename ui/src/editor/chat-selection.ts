import { Extension } from '@tiptap/core';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';

interface SelectionBounds {
  from: number;
  to: number;
}

export const CHAT_SELECTION = new PluginKey<DecorationSet>('vivarium-chat-selection');

export const ChatSelection = Extension.create({
  name: 'chatSelection',
  addProseMirrorPlugins() {
    return [new Plugin<DecorationSet>({
      key: CHAT_SELECTION,
      state: {
        init: () => DecorationSet.empty,
        apply(transaction, old) {
          const bounds = transaction.getMeta(CHAT_SELECTION) as SelectionBounds | null | undefined;
          if (bounds) return DecorationSet.create(transaction.doc, [
            Decoration.inline(bounds.from, bounds.to, { class: 'vv-select' }),
          ]);
          return bounds === null || transaction.docChanged ? DecorationSet.empty : old;
        },
      },
      props: { decorations: (state) => CHAT_SELECTION.getState(state) },
    })];
  },
});
