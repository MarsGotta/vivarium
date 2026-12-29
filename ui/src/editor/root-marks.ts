// The quiet mark in the margin of a sentence that was kept in a root, and what a selection gives «Añadir a una raíz».
import { Extension, type Editor } from '@tiptap/core';
import { Plugin, PluginKey, NodeSelection } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { onceWhole } from './half-written';

/** A sentence that was kept, and what its mark says on hover. */
export interface RootMark {
  readonly words: string;
  readonly label: string;
}

export interface RootSelection {
  readonly words: string;
  /** The block's id, when a whole block that is no paragraph of text is selected (a picture, a table). */
  readonly block: string | null;
  readonly image: boolean;
  readonly anchor: { top: number; left: number; bottom: number };
}

const ROOT_MARKS = new PluginKey<DecorationSet>('vivarium-root-marks');

function flat(text: string): string {
  return text.replace(/\s+/gu, ' ').trim();
}

function glyph(label: string): HTMLElement {
  const mark = document.createElement('span');
  mark.className = 'vv-root-mark';
  mark.contentEditable = 'false';
  mark.setAttribute('role', 'img');
  mark.setAttribute('aria-label', label);
  mark.title = label;
  const icon = document.createElement('ki-icon');
  icon.setAttribute('name', 'network');
  mark.append(icon);
  return mark;
}

/** The mark of each sentence, in the first block of text that holds it. */
function marksIn(doc: ProseNode, marks: readonly RootMark[]): DecorationSet {
  const places: { pos: number; text: string }[] = [];
  doc.descendants((node, pos) => {
    if (node.isTextblock) places.push({ pos: pos + 1, text: flat(node.textContent) });
  });
  return DecorationSet.create(doc, marks.flatMap((mark) => {
    const wanted = flat(mark.words);
    const found = places.find((place) => wanted && (place.text.includes(wanted) || wanted.startsWith(place.text) && place.text.length > 20));
    return found ? [Decoration.widget(found.pos, () => glyph(mark.label), { side: -1, key: mark.label })] : [];
  }));
}

export const RootMarksExtension = Extension.create({
  name: 'rootMarks',
  addProseMirrorPlugins: () => [
    new Plugin<DecorationSet>({
      key: ROOT_MARKS,
      state: {
        init: () => DecorationSet.empty,
        apply: (tr, old) => {
          const marks = tr.getMeta(ROOT_MARKS) as readonly RootMark[] | undefined;
          return marks ? marksIn(tr.doc, marks) : old.map(tr.mapping, tr.doc);
        },
      },
      props: { decorations: onceWhole((state) => ROOT_MARKS.getState(state)) },
    }),
  ],
});

export function showRootMarks(editor: Editor, marks: readonly RootMark[]): void {
  editor.view.dispatch(editor.state.tr.setMeta(ROOT_MARKS, marks));
}

/** The words selected, or the whole block: a locked part too, since nothing in it changes. */
export function rootSelection(editor: Editor, blockId: string): RootSelection | null {
  const { selection, doc } = editor.state;
  if (selection.empty) return null;
  const kept = selection instanceof NodeSelection ? wholeBlock(selection.node, blockId) : { words: doc.textBetween(selection.from, selection.to, ' ', ' ').trim(), block: null, image: false };
  if (!kept.words && !kept.block) return null;
  const start = editor.view.coordsAtPos(selection.from);
  const end = editor.view.coordsAtPos(selection.to);
  return { ...kept, anchor: { top: start.top, left: start.left, bottom: Math.max(start.bottom, end.bottom) } };
}

/** A block selected whole: its words are its caption, or what it says. */
export function wholeBlock(node: ProseNode, blockId: string): Omit<RootSelection, 'anchor'> {
  const id = String(node.attrs[blockId] ?? '');
  const words = flat(String(node.attrs['alt'] ?? node.textContent));
  return { words, block: id || null, image: node.type.name === 'image' };
}
