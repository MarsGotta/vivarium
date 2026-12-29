import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import { onceWhole } from './half-written';

export const UNKNOWN_NAME_KEY = new PluginKey<DecorationSet>('vivarium-unknown-names');

/** Marks every whole-word appearance of the given words with the dashed underline of a name that is not a root. The text is never touched. */
export function unknownNameDecorations(doc: ProseNode, words: readonly string[]): DecorationSet {
  if (words.length === 0) return DecorationSet.empty;
  const found: Decoration[] = [];
  doc.descendants((node, position) => {
    if (!node.isTextblock) return true;
    const text = node.textContent;
    for (const word of words) {
      for (let at = text.indexOf(word); at >= 0; at = text.indexOf(word, at + word.length)) {
        const before = text[at - 1] ?? ' ';
        const after = text[at + word.length] ?? ' ';
        if (/[\p{L}\p{N}_]/u.test(before) || /[\p{L}\p{N}_]/u.test(after)) continue;
        found.push(Decoration.inline(position + 1 + at, position + 1 + at + word.length, { class: 'vv-unknown-name' }));
      }
    }
    return false;
  });
  return DecorationSet.create(doc, found);
}

export const UnknownNameMarks = Extension.create({
  name: 'unknownNameMarks',
  addProseMirrorPlugins() {
    return [
      new Plugin({
        key: UNKNOWN_NAME_KEY,
        state: {
          init: () => DecorationSet.empty,
          apply: (tr, old) => (tr.getMeta(UNKNOWN_NAME_KEY) as DecorationSet | undefined) ?? old.map(tr.mapping, tr.doc),
        },
        props: { decorations: onceWhole((state) => UNKNOWN_NAME_KEY.getState(state)) },
      }),
    ];
  },
});
