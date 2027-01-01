// Files reaching the text: pasted, dropped from Finder onto it, or chosen from «/» «Imagen o archivo». Each file goes to the
// engine as bytes, which copies it in beside the document; the block that links to it is put where the file was dropped. A
// moss line shows where a drop will land. A text that is protected takes none: it says why, calmly.
import { type Editor, Extension } from '@tiptap/core';
import { type Node as ProseNode } from '@tiptap/pm/model';
import { Plugin, PluginKey } from '@tiptap/pm/state';
import { Decoration, DecorationSet, type EditorView } from '@tiptap/pm/view';
import { es } from '../copy/es';
import { mediaRefusal } from '../copy/media';
import type { ErrorCode, MediaBlockKind } from '../engine/bindings';
import { kindOfName } from '../engine/media';
import { BLOCK_ID, MEDIA, PARAGRAPH } from '../rules/writing/blocks';
import { newBlockId } from '../rules/ids';
import { bytesOf } from '../engine/media-bytes';

export interface MediaFilesOptions {
  /** Whether this text takes media. */
  allowed: () => boolean;
  /** Copies a file in beside the document; the path of the copy, relative to the document. Throws what the engine refuses. */
  add: (name: string, bytes: Uint8Array) => Promise<string>;
  /** As `add`, for a file of any format, which is linked and never shown. */
  attach?: (name: string, bytes: Uint8Array) => Promise<string>;
  /** Says one calm line to the author. */
  say: (line: string) => void;
  /** The document the text is showing now: a file belongs to the one it was added in, never to the next one opened. */
  owner: () => string | null;
}

declare module '@tiptap/core' {
  interface Storage {
    mediaFiles: { bring: (files: File[]) => void; attach: (files: File[]) => void };
  }
}

/** One import: the options of the text, and whether the files are attached as they are. */
type Importing = MediaFilesOptions & { readonly attached?: boolean };

const KEY = new PluginKey<number | null>('vivarium-media-drop');

/** Where the files being copied in will land: kept up to date through everything typed while the copy runs. */
interface Place {
  from: number;
  to: number;
  /** Whether the place is an empty paragraph the blocks may take. */
  empty: boolean;
}

interface PendingMeta {
  add?: { id: number; place: Place };
  remove?: number;
}

const PENDING = new PluginKey<Map<number, Place>>('vivarium-media-pending');

let nextPending = 0;

const PICTURES = 'image/png,image/jpeg,image/gif,image/webp,image/avif,image/svg+xml,.heic,.heif';

const SOUNDS = 'audio/*,.m4a,.mp3,.wav,.aac,.ogg';

const FILMS = 'video/*,.mp4,.m4v,.mov,.webm';

const ACCEPT = `${PICTURES},${SOUNDS},${FILMS}`;

const ACCEPT_OF: Readonly<Record<MediaBlockKind, string>> = { image: PICTURES, audio: SOUNDS, video: FILMS };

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

/**
 * Puts the blocks of the copied files at `place`, mapped through what was typed meanwhile: in the place of the empty paragraph
 * the caret was in when it is still empty, and otherwise as blocks of their own after it, never inside the typed text. A line
 * to go on in is added only when the blocks end the text.
 */
function insertBlocks(view: EditorView, place: Place, blocks: readonly ProseNode[]): void {
  const { state } = view;
  const paragraph = state.schema.nodes[PARAGRAPH]?.create({ [BLOCK_ID]: newBlockId() });
  const size = state.doc.content.size;
  const to = Math.min(place.to, size);
  const from = Math.min(place.from, to);
  const first = state.doc.resolve(from).nodeAfter;
  const stillEmpty = place.empty && first?.type.name === PARAGRAPH && first.content.size === 0 && from + first.nodeSize === to;
  const start = stillEmpty ? from : to;
  const next = state.doc.resolve(to).nodeAfter;
  const nodes = !next && paragraph ? [...blocks, paragraph] : [...blocks];
  view.dispatch(state.tr.replaceWith(start, to, nodes).scrollIntoView());
}

/** The place a pending import has now, and forgets it. */
function takePlace(view: EditorView, id: number): Place | undefined {
  const place = PENDING.getState(view.state)?.get(id);
  if (!view.isDestroyed) view.dispatch(view.state.tr.setMeta(PENDING, { remove: id } satisfies PendingMeta));
  return place;
}

/** The block that stands for a file that came in: a player for a sound or a film, a picture, or else a link to it. */
function blockOf(view: EditorView, name: string, path: string, attached: boolean): ProseNode {
  const { schema } = view.state;
  const kind = kindOfName(path);
  // A link to a picture is a link, as the file reads it: only «Imagen» puts the picture itself.
  if (attached && (kind === null || kind === 'image')) {
    const words = schema.text(name, [schema.marks['link']!.create({ href: path })]);
    return schema.nodes[PARAGRAPH]!.create({ [BLOCK_ID]: newBlockId() }, words);
  }
  return schema.nodes[MEDIA]!.create({ [BLOCK_ID]: newBlockId(), fileKind: kind ?? 'image', text: '', path });
}

/** Copies the files in one after the other, each in the document the import began in; the blocks of those that came in. */
async function copyAll(view: EditorView, files: readonly File[], owner: string | null, options: Importing): Promise<{ blocks: ProseNode[]; left: boolean }> {
  const blocks: ProseNode[] = [];
  for (const file of files) {
    if (view.isDestroyed || options.owner() !== owner) return { blocks, left: true };
    try {
      const attach = options.attached ? options.attach : undefined;
      const path = await (attach ?? options.add)(nameOf(file), await bytesOf(file));
      blocks.push(blockOf(view, nameOf(file), path, attach !== undefined));
    } catch (error) {
      options.say(refusalLine(error));
    }
  }
  return { blocks, left: false };
}

/** Whether the text is still the document the import began in, and still takes media. */
function stillHere(view: EditorView, owner: string | null, options: MediaFilesOptions): boolean {
  return options.owner() === owner && options.allowed() && view.editable;
}

async function bringIn(view: EditorView, files: readonly File[], at: { from: number; to: number } | number, options: Importing): Promise<void> {
  if (!options.allowed() || !view.editable) {
    options.say(es.blocks.protectedLine);
    return;
  }
  // Each import belongs to the document it started in.
  const owner = options.owner();
  const range = typeof at === 'number' ? { from: at, to: at, empty: false } : { ...at, empty: true };
  const id = nextPending++;
  view.dispatch(view.state.tr.setMeta(PENDING, { add: { id, place: range } } satisfies PendingMeta));
  const { blocks, left } = await copyAll(view, files, owner, options);
  if (view.isDestroyed) return;
  const place = takePlace(view, id);
  if (blocks.length > 0 && place && stillHere(view, owner, options)) insertBlocks(view, place, blocks);
  else if (blocks.length > 0 || left) options.say(es.media.leftBehind);
}

/** The system's file picker: what is chosen is handed on. With `accept` it offers those files only. */
export function chooseFiles(chosen: (files: File[]) => void, accept = ACCEPT, multiple = true): void {
  const input = document.createElement('input');
  input.type = 'file';
  input.multiple = multiple;
  input.accept = accept;
  input.setAttribute('aria-label', es.media.picker);
  input.addEventListener('change', () => {
    const files = [...(input.files ?? [])];
    if (files.length > 0) chosen(files);
  });
  input.click();
}

const HEADER_PICTURES = 'image/png,image/jpeg,image/gif,image/webp,image/heic,image/heif,.heic,.heif';

/** The picker of a part's header image: one picture, of the formats a header takes. */
export function choosePicture(chosen: (file: File) => void): void {
  chooseFiles((files) => chosen(files[0] as File), HEADER_PICTURES, false);
}

/** The picker of «Archivo»: files of any format, to be attached beside the document. */
export function pickFile(editor: Editor): void {
  chooseFiles((files) => editor.storage.mediaFiles.attach(files), '');
}

/** The picker the «/» menu opens, for files of one kind when it is given: the files chosen go where the caret was. */
export function pickMedia(editor: Editor, kind: MediaBlockKind | null = null): void {
  chooseFiles((files) => editor.storage.mediaFiles.bring(files), kind ? ACCEPT_OF[kind] : ACCEPT);
}

function dropEvents(options: MediaFilesOptions): Record<string, (view: EditorView, event: Event) => boolean> {
  const hasFiles = (event: DragEvent): boolean => event.dataTransfer?.types.includes('Files') === true;
  return {
    dragover: (view, event) => {
      if (!hasFiles(event as DragEvent)) return false;
      const { clientX, clientY } = event as DragEvent;
      event.preventDefault();
      event.stopPropagation();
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
      // Handled here: the page around the text (a root's gallery) must not take the same drop again.
      event.preventDefault();
      event.stopPropagation();
      const at = boundaryAt(view, { left: clientX, top: clientY });
      view.dispatch(view.state.tr.setMeta(KEY, { at: null }));
      void bringIn(view, files, at, options);
      return true;
    },
  };
}

/** The places of the imports under way, kept true through what is typed meanwhile. */
function pendingPlugin(): Plugin<Map<number, Place>> {
  return new Plugin<Map<number, Place>>({
    key: PENDING,
    state: {
      init: () => new Map<number, Place>(),
      apply: (tr, previous) => {
        const meta = tr.getMeta(PENDING) as PendingMeta | undefined;
        if (!tr.docChanged && !meta) return previous;
        const next = new Map<number, Place>();
        for (const [id, place] of previous) {
          if (meta?.remove === id) continue;
          next.set(id, tr.docChanged ? { ...place, from: tr.mapping.map(place.from, -1), to: tr.mapping.map(place.to, 1) } : place);
        }
        if (meta?.add) next.set(meta.add.id, meta.add.place);
        return next;
      },
    },
  });
}

export const MediaFiles = Extension.create<MediaFilesOptions>({
  name: 'mediaFiles',
  addOptions() {
    return { allowed: () => false, add: () => Promise.reject(new Error('no document')), say: () => undefined, owner: () => null };
  },
  addStorage() {
    return { bring: (): void => undefined, attach: (): void => undefined };
  },
  onCreate() {
    const options = this.options;
    const put = (files: File[], importing: Importing): void => {
      const view = this.editor.view;
      void bringIn(view, files, caretBlock(view).empty ? caretBlock(view) : caretBlock(view).to, importing);
    };
    this.storage.bring = (files: File[]): void => put(files, options);
    this.storage.attach = (files: File[]): void => put(files, { ...options, attached: true });
  },
  addProseMirrorPlugins() {
    const options = this.options;
    return [
      pendingPlugin(),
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
            // Copied text that carries a picture of itself as well (a sheet, a page) pastes as text: only a bare file is a file.
            if (files.length === 0 || (event.clipboardData?.getData('text/plain') ?? '').trim() !== '') return false;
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
