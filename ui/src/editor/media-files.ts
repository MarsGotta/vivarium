// Files reaching the text: pasted, dropped from Finder onto it, or chosen from «/» «Imagen o archivo». Each file goes to the
// engine as bytes, which copies it in beside the document; the block that links to it is put where the file was dropped. A
// moss line shows where a drop will land. A part of the novel takes no media: it says why, calmly.
import { type Editor, Extension } from '@tiptap/core';
import { type Node as ProseNode } from '@tiptap/pm/model';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet, type EditorView } from '@tiptap/pm/view';
import { es } from '../copy/es';
import { mediaRefusal } from '../copy/media';
import type { ErrorCode } from '../engine/bindings';
import { kindOfName } from '../engine/media';
import { BLOCK_ID, MEDIA, PARAGRAPH } from '../rules/blocks';
import { newBlockId } from '../rules/ids';

export interface MediaFilesOptions {
  /** Whether this text takes media: a part of the novel does not. */
  allowed: () => boolean;
  /** Copies a file in beside the document; the path of the copy, relative to the document. Throws what the engine refuses. */
  add: (name: string, bytes: Uint8Array) => Promise<string>;
  /** Says one calm line to the author. */
  say: (line: string) => void;
}

declare module '@tiptap/core' {
  interface Storage {
    mediaFiles: { bring: (files: File[]) => void };
  }
}

const KEY = new PluginKey<number | null>('vivarium-media-drop');

const ACCEPT = 'image/png,image/jpeg,image/gif,image/webp,image/avif,image/svg+xml,.heic,.heif,audio/*,video/*,.m4a,.mp3,.wav,.aac,.ogg,.mp4,.m4v,.mov,.webm';

/** Where a drop at a point lands: between two blocks, on the side of the block under the pointer that the pointer is nearer. */
function boundaryAt(view: EditorView, point: { left: number; top: number }): number {
  const found = view.posAtCoords(point);
  if (!found) return view.state.doc.content.size;
  const $pos = view.state.doc.resolve(found.pos);
  if ($pos.depth === 0) return found.pos;
  const start = $pos.before(1);
  const dom = view.nodeDOM(start);
  if (!(dom instanceof HTMLElement)) return $pos.after(1);
  const box = dom.getBoundingClientRect();
  return point.top < box.top + box.height / 2 ? start : $pos.after(1);
}

/** The block the caret is in: its range, and whether it is an empty paragraph the new blocks may take the place of. */
function caretBlock(view: EditorView): { from: number; to: number; empty: boolean } {
  const { $from } = view.state.selection;
  if ($from.depth === 0) return { from: $from.pos, to: $from.pos, empty: false };
  const node = $from.node(1);
  const empty = node.type.name === PARAGRAPH && node.content.size === 0;
  return { from: $from.before(1), to: $from.after(1), empty };
}

function filesOf(transfer: DataTransfer | null): File[] {
  return transfer ? [...transfer.files] : [];
}

export function nameOf(file: File): string {
  if (file.name) return file.name;
  const extension = file.type.split('/').pop()?.replace('svg+xml', 'svg').replace('jpeg', 'jpg') ?? 'png';
  return `${es.media.pasted}.${extension}`;
}

/** What the engine refused, as the author reads it. */
export function refusalLine(error: unknown): string {
  const code = (error as { code?: ErrorCode } | null)?.code;
  return (code && mediaRefusal(code)) ?? es.media.failed;
}

/** Puts the blocks of the copied files at `at`, or in the place of the empty paragraph the caret is in, with a paragraph to go on in. */
function insertBlocks(view: EditorView, at: { from: number; to: number } | number, blocks: readonly ProseNode[]): void {
  const { state } = view;
  const paragraph = state.schema.nodes[PARAGRAPH]?.create({ [BLOCK_ID]: newBlockId() });
  const range = typeof at === 'number' ? { from: at, to: at } : at;
  const from = Math.min(range.from, state.doc.content.size);
  const to = Math.min(range.to, state.doc.content.size);
  const next = state.doc.resolve(to).nodeAfter;
  // A line to write on is added only when the blocks end the text: nothing is put between them and what follows.
  const needsParagraph = !next;
  const nodes = needsParagraph && paragraph ? [...blocks, paragraph] : [...blocks];
  view.dispatch(state.tr.replaceWith(from, to, nodes).scrollIntoView());
}

async function bringIn(view: EditorView, files: readonly File[], at: { from: number; to: number } | number, options: MediaFilesOptions): Promise<void> {
  if (!options.allowed()) {
    options.say(es.media.inBranch);
    return;
  }
  const blocks: ProseNode[] = [];
  for (const file of files) {
    const name = nameOf(file);
    try {
      const path = await options.add(name, new Uint8Array(await file.arrayBuffer()));
      const kind = kindOfName(path) ?? 'image';
      blocks.push(view.state.schema.nodes[MEDIA]!.create({ [BLOCK_ID]: newBlockId(), fileKind: kind, text: '', path }));
    } catch (error) {
      options.say(refusalLine(error));
    }
  }
  if (blocks.length > 0 && !view.isDestroyed) insertBlocks(view, at, blocks);
}

/** The system's file picker: what is chosen is handed on. */
export function chooseFiles(chosen: (files: File[]) => void): void {
  const input = document.createElement('input');
  input.type = 'file';
  input.multiple = true;
  input.accept = ACCEPT;
  input.setAttribute('aria-label', es.media.picker);
  input.addEventListener('change', () => {
    const files = [...(input.files ?? [])];
    if (files.length > 0) chosen(files);
  });
  input.click();
}

/** The picker the «/» menu opens: the files chosen go where the caret was. */
export function pickMedia(editor: Editor): void {
  chooseFiles((files) => editor.storage.mediaFiles.bring(files));
}

function dropEvents(options: MediaFilesOptions): Record<string, (view: EditorView, event: Event) => boolean> {
  const hasFiles = (event: DragEvent): boolean => event.dataTransfer?.types.includes('Files') === true;
  return {
    dragover: (view, event) => {
      if (!hasFiles(event as DragEvent)) return false;
      const { clientX, clientY } = event as DragEvent;
      event.preventDefault();
      const at = boundaryAt(view, { left: clientX, top: clientY });
      if (KEY.getState(view.state) !== at) view.dispatch(view.state.tr.setMeta(KEY, { at }));
      return true;
    },
    dragleave: (view, event) => {
      if (!hasFiles(event as DragEvent) || view.dom.contains((event as DragEvent).relatedTarget as Node | null)) return false;
      view.dispatch(view.state.tr.setMeta(KEY, { at: null }));
      return false;
    },
    drop: (view, event) => {
      const { dataTransfer, clientX, clientY } = event as DragEvent;
      const files = filesOf(dataTransfer);
      if (files.length === 0) return false;
      event.preventDefault();
      const at = boundaryAt(view, { left: clientX, top: clientY });
      view.dispatch(view.state.tr.setMeta(KEY, { at: null }));
      void bringIn(view, files, at, options);
      return true;
    },
  };
}

export const MediaFiles = Extension.create<MediaFilesOptions>({
  name: 'mediaFiles',
  addOptions() {
    return { allowed: () => false, add: () => Promise.reject(new Error('no document')), say: () => undefined };
  },
  addStorage() {
    return { bring: (): void => undefined };
  },
  onCreate() {
    const options = this.options;
    this.storage.bring = (files: File[]): void => {
      const view = this.editor.view;
      void bringIn(view, files, caretBlock(view).empty ? caretBlock(view) : caretBlock(view).to, options);
    };
  },
  addProseMirrorPlugins() {
    const options = this.options;
    return [
      new Plugin<number | null>({
        key: KEY,
        state: {
          init: () => null,
          apply: (tr, previous) => {
            const meta = tr.getMeta(KEY) as { at: number | null } | undefined;
            if (meta) return meta.at;
            return previous === null ? null : tr.docChanged ? null : previous;
          },
        },
        props: {
          decorations: (state) => {
            const at = KEY.getState(state);
            if (at === null || at === undefined) return null;
            const line = document.createElement('div');
            line.className = 'vv-media-drop';
            line.setAttribute('aria-hidden', 'true');
            return DecorationSet.create(state.doc, [Decoration.widget(at, () => line, { side: -1, key: 'media-drop' })]);
          },
          handlePaste: (view, event) => {
            const files = filesOf(event.clipboardData);
            if (files.length === 0) return false;
            event.preventDefault();
            const block = caretBlock(view);
            void bringIn(view, files, block.empty ? block : block.to, options);
            return true;
          },
          handleDOMEvents: dropEvents(options),
        },
      }),
    ];
  },
});

/** One quiet line, centred on the text's area and clear of the status bar, that goes by itself: why a file was not added. */
export function sayQuietly(line: string): void {
  document.querySelector('.vv-media-note')?.remove();
  const note = document.createElement('p');
  note.className = 'vv-media-note';
  note.setAttribute('role', 'status');
  note.textContent = line;
  const area = document.querySelector('main')?.getBoundingClientRect();
  if (area) note.style.left = `${Math.round(area.left + area.width / 2)}px`;
  document.body.append(note);
  setTimeout(() => note.remove(), 7000);
}
