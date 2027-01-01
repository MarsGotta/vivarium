// The mark in the margin of a sentence that was kept in a root, with its card, and what a selection gives «Añadir a una raíz».
import { Extension, type Editor } from '@tiptap/core';
import { Plugin, PluginKey, NodeSelection } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { onceWhole } from './half-written';

/** A sentence that was kept: what its mark is called, and the root and what of it its card shows. */
export interface RootMark {
  readonly words: string;
  readonly label: string;
  readonly name: string;
  readonly kept: string;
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

/** The card beside a mark (AnadirRaizHecho). Its mark's name already says it to whoever cannot see it. */
function noteOf({ name, kept }: RootMark): HTMLElement {
  const note = document.createElement('span');
  note.className = 'vv-pop vv-root-note';
  note.setAttribute('aria-hidden', 'true');
  const [root, words] = [document.createElement('b'), document.createElement('span')];
  root.textContent = name;
  words.textContent = kept;
  note.append(root, words);
  return note;
}

/**
 * Shows the card of `mark` while the pointer or the focus is on it, and only then, so that its words are never among those of
 * the text. It stands under the mark where the margin has no room for it.
 */
function showsNote(mark: HTMLElement, said: RootMark): void {
  let note: HTMLElement | null = null;
  const show = (): void => {
    if (note) return;
    note = noteOf(said);
    mark.append(note);
    const edge = mark.closest('main')?.getBoundingClientRect().left ?? 0;
    note.toggleAttribute('data-under', note.getBoundingClientRect().left < edge);
  };
  const hide = (): void => {
    if (mark.matches(':hover, :focus')) return;
    note?.remove();
    note = null;
  };
  mark.addEventListener('pointerenter', show);
  mark.addEventListener('focus', show);
  mark.addEventListener('pointerleave', hide);
  mark.addEventListener('blur', hide);
}

function glyph(said: RootMark): HTMLElement {
  const mark = document.createElement('span');
  mark.className = 'vv-root-mark';
  mark.contentEditable = 'false';
  mark.tabIndex = 0;
  mark.setAttribute('role', 'img');
  mark.setAttribute('aria-label', said.label);
  const icon = document.createElement('ki-icon');
  icon.setAttribute('name', 'network');
  mark.append(icon);
  showsNote(mark, said);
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
    return found ? [Decoration.widget(found.pos, () => glyph(mark), { side: -1, key: mark.label, stopEvent: () => true })] : [];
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
