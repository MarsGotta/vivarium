// A picture still to be put in its place: a quiet box under the empty line it will take, where a file is dropped, pasted or
// chosen. It is only on the screen: the text holds nothing until the file is there, and writing on the line sends it away.
import { type Editor, Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { type EditorState, Plugin, PluginKey, TextSelection } from '@tiptap/pm/state';
import { Decoration, DecorationSet } from '@tiptap/pm/view';
import { es } from '../copy/es';
import { BLOCK_ID, PARAGRAPH } from '../rules/writing/blocks';
import { pickMedia } from './media-files';

/** The id of the empty line that waits for a picture. */
const KEY = new PluginKey<string | null>('vivarium-media-waiting');

function lineOf(doc: ProseNode, id: string | null): number | null {
  let found: number | null = null;
  if (id === null) return null;
  doc.forEach((node, pos) => {
    if (node.attrs[BLOCK_ID] === id && node.type.name === PARAGRAPH && node.content.size === 0) found = pos;
  });
  return found;
}

/** Opens the box under the empty line the caret is on; in a line that holds words, the file is chosen at once. */
export function waitForPicture(editor: Editor): void {
  const { state, view } = editor;
  const line = state.selection.$from.depth === 1 ? state.selection.$from.parent : null;
  const id: unknown = line?.attrs[BLOCK_ID];
  if (!line || line.type.name !== PARAGRAPH || line.content.size > 0 || typeof id !== 'string') {
    pickMedia(editor, 'image');
    return;
  }
  view.dispatch(state.tr.setMeta(KEY, { id }));
  view.focus();
}

/** Puts the caret on the line that waits, so that what comes in takes its place. */
function goToLine(editor: Editor): void {
  const { state, view } = editor;
  const pos = lineOf(state.doc, KEY.getState(state) ?? null);
  if (pos !== null) view.dispatch(state.tr.setSelection(TextSelection.create(state.doc, pos + 1)));
}

function box(editor: Editor): HTMLElement {
  const element = document.createElement('div');
  element.className = 'vv-media-waiting';
  element.contentEditable = 'false';
  const icon = document.createElement('ki-icon');
  icon.setAttribute('name', 'image-plus');
  icon.setAttribute('aria-hidden', 'true');
  const line = document.createElement('span');
  line.textContent = es.insert.dropPicture;
  const button = document.createElement('ki-button');
  button.setAttribute('variant', 'secondary');
  button.setAttribute('size', 'xs');
  button.textContent = es.insert.chooseFile;
  button.addEventListener('click', () => {
    goToLine(editor);
    pickMedia(editor, 'image');
  });
  element.addEventListener('mousedown', (event) => event.preventDefault());
  element.addEventListener('drop', (event) => {
    const files = [...(event.dataTransfer?.files ?? [])];
    if (files.length === 0) return;
    event.preventDefault();
    event.stopPropagation();
    goToLine(editor);
    editor.storage.mediaFiles.bring(files);
  });
  element.append(icon, line, button);
  return element;
}

function draw(state: EditorState, editor: Editor): DecorationSet {
  const id = KEY.getState(state) ?? null;
  const pos = lineOf(state.doc, id);
  if (pos === null) return DecorationSet.empty;
  return DecorationSet.create(state.doc, [Decoration.widget(pos + 2, () => box(editor), { side: -1, key: `waiting-${id}`, ignoreSelection: true, stopEvent: () => true })]);
}

export const MediaWaiting = Extension.create({
  name: 'mediaWaiting',
  addProseMirrorPlugins() {
    const { editor } = this;
    return [
      new Plugin<string | null>({
        key: KEY,
        state: {
          init: () => null,
          apply: (tr, previous, _before, state) => {
            const meta = tr.getMeta(KEY) as { id: string | null } | undefined;
            const id = meta ? meta.id : previous;
            return lineOf(state.doc, id) === null ? null : id;
          },
        },
        props: {
          decorations: (state) => draw(state, editor),
          handleKeyDown: (view, event) => {
            if (event.key !== 'Escape' || !KEY.getState(view.state)) return false;
            view.dispatch(view.state.tr.setMeta(KEY, { id: null }));
            return true;
          },
        },
      }),
    ];
  },
});
