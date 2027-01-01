// A paragraph written all in italics, in a document that keeps dated notes (the practice guide's «Anotado el …»), is a note
// about the text rather than the text: it is drawn in the third ink, as GuiaPractica draws it. Only a decoration: the
// document is as it was.
import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import { PARAGRAPH } from '../rules/writing/blocks';

const KEY = new PluginKey<DecorationSet>('vivarium-notes');

/** Whether every word of the paragraph is in italics. */
function allItalic(paragraph: ProseNode): boolean {
  let words = false;
  let plain = false;
  paragraph.forEach((child) => {
    if (!child.isText || !child.text?.trim()) return;
    words = true;
    if (!child.marks.some((mark) => mark.type.name === 'italic')) plain = true;
  });
  return words && !plain;
}

function notesOf(doc: ProseNode): DecorationSet {
  const found: Decoration[] = [];
  doc.forEach((node, pos) => {
    if (node.type.name === PARAGRAPH && allItalic(node)) found.push(Decoration.node(pos, pos + node.nodeSize, { class: 'vv-note' }));
  });
  return DecorationSet.create(doc, found);
}

export const NoteMarks = Extension.create({
  name: 'noteMarks',
  addProseMirrorPlugins() {
    return [new Plugin({
      key: KEY,
      state: {
        init: (_config, state) => notesOf(state.doc),
        apply: (tr, old) => (tr.docChanged ? notesOf(tr.doc) : old),
      },
      props: { decorations: (state) => KEY.getState(state) },
    })];
  },
});
