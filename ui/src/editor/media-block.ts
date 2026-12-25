// A picture, a sound or a film on its own line of a document. The picture shows with its description under it, the
// description is the alt text the file keeps and can be edited right there; a sound or a film shows its player with its
// caption. The node holds the path as the file writes it: the address the window loads from is worked out when it is drawn
// and never kept. A file that is not there shows a quiet placeholder, never an error.
import { Node } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import type { NodeView } from '@tiptap/pm/view';
import { es } from '../copy/es';
import { fill } from '../copy/es';
import { fileNameOf } from '../engine/media';
import { BLOCK_ID, MEDIA } from '../rules/blocks';
import { audioRow } from './media-audio';
import { openMediaViewer } from './media-viewer';

export interface MediaBlockOptions {
  /** The address the window loads a link of the document from, or null when it may not be shown. */
  url: (path: string) => string | null;
}

export type Kind = 'image' | 'audio' | 'video';

/** A picture, a sound or a film: an atom, never edited as text. */
export const MediaBlock = Node.create<MediaBlockOptions>({
  name: MEDIA,
  group: 'block',
  atom: true,
  selectable: true,
  draggable: false,
  addOptions() {
    return { url: () => null };
  },
  addAttributes() {
    return {
      [BLOCK_ID]: { default: null, rendered: false },
      fileKind: { default: 'image', rendered: false },
      text: { default: '', rendered: false },
      path: { default: '', rendered: false },
    };
  },
  parseHTML() {
    return [];
  },
  renderHTML({ node }) {
    return ['figure', { class: 'vv-media' }, String(node.attrs['text'] ?? '')];
  },
  addNodeView() {
    const { url } = this.options;
    return ({ node, getPos, editor }) =>
      new MediaView(node, url, (text) => {
        const at = getPos();
        if (at === undefined) return;
        editor.view.dispatch(editor.state.tr.setNodeAttribute(at, 'text', text));
      });
  },
});

function element<K extends keyof HTMLElementTagNameMap>(tag: K, className?: string): HTMLElementTagNameMap[K] {
  const made = document.createElement(tag);
  if (className) made.className = className;
  return made;
}

/** The file's player: the picture that opens in the viewer, or the system's own player of a sound or a film. */
export function mediaPlayer(kind: Kind, src: string, path: string, text: () => string): HTMLElement {
  if (kind === 'audio') return sound(src, path, text);
  if (kind === 'video') return film(src, path, text);
  return picture(src, path, text);
}

/** The picture, which opens in the viewer when it is clicked or chosen with the keyboard. */
function picture(src: string, path: string, text: () => string): HTMLElement {
  const alt = text();
  const box = element('div', 'vv-media-picture');
  const open = element('button', 'vv-media-open');
  open.type = 'button';
  open.setAttribute('aria-label', alt ? fill(es.media.openImage, { alt }) : es.media.openImageNoAlt);
  const image = element('img');
  image.alt = alt;
  image.src = src;
  image.draggable = false;
  image.addEventListener('error', () => box.replaceChildren(missingBox('image', path)));
  open.append(image);
  open.addEventListener('click', () => openMediaViewer([{ src, name: text() || fileNameOf(path) }], 0, open));
  box.append(open);
  return box;
}

/** The sound, in a quiet row of its own: the system's bar is loud, and Kimen's player refuses the address the files are loaded from. */
function sound(src: string, path: string, text: () => string): HTMLElement {
  const row = audioRow(src, text() || fileNameOf(path), () => row.replaceWith(missingBox('audio', path)));
  return row;
}

/** The film, in the system's own player, showing its first frame until it is played. */
function film(src: string, path: string, text: () => string): HTMLElement {
  const player = element('video', 'vv-media-film');
  player.controls = true;
  player.preload = 'metadata';
  player.playsInline = true;
  player.src = `${src}#t=0.001`;
  player.setAttribute('aria-label', text() || fileNameOf(path));
  player.addEventListener('error', () => player.replaceWith(missingBox('video', path)));
  return player;
}

/** The file that is not there: its name, in a quiet box. */
export function missingBox(kind: Kind, path: string): HTMLElement {
  const box = element('div', 'vv-media-missing');
  const icon = element('ki-icon');
  icon.setAttribute('name', 'image-off');
  icon.setAttribute('aria-hidden', 'true');
  const name = element('span');
  name.textContent = fileNameOf(path);
  box.append(icon, name);
  box.title = kind === 'image' ? es.media.imageMissing : kind === 'audio' ? es.media.soundMissing : es.media.filmMissing;
  return box;
}

/** The block's figure: the file, then the line that describes it. */
class MediaView implements NodeView {
  readonly dom = element('figure', 'vv-media');
  private readonly caption = element('input', 'vv-media-caption');
  private readonly stage = element('div', 'vv-media-stage');
  private node: ProseNode;
  private shownKey = '';

  constructor(
    node: ProseNode,
    private readonly url: (path: string) => string | null,
    private readonly describe: (text: string) => void,
  ) {
    this.node = node;
    this.caption.type = 'text';
    this.caption.setAttribute('aria-label', es.media.captionLabel);
    this.caption.autocomplete = 'off';
    this.caption.spellcheck = false;
    this.caption.addEventListener('input', () => this.describe(this.caption.value));
    const line = element('figcaption');
    line.append(this.caption);
    this.dom.append(this.stage, line);
    this.render();
  }

  update(node: ProseNode): boolean {
    if (node.type !== this.node.type) return false;
    const moved = node.attrs['path'] !== this.node.attrs['path'] || node.attrs['fileKind'] !== this.node.attrs['fileKind'];
    this.node = node;
    if (moved) this.render();
    else this.syncCaption();
    return true;
  }

  private kind(): Kind {
    return this.node.attrs['fileKind'] as Kind;
  }

  private text(): string {
    return String(this.node.attrs['text'] ?? '');
  }

  private render(): void {
    const kind = this.kind();
    const path = String(this.node.attrs['path'] ?? '');
    this.dom.dataset['kind'] = kind;
    this.dom.dataset['blockId'] = String(this.node.attrs[BLOCK_ID] ?? '');
    this.caption.placeholder = kind === 'image' ? es.media.imageCaption : es.media.soundCaption;
    this.syncCaption();
    const key = `${kind}|${path}`;
    if (key === this.shownKey) return;
    this.shownKey = key;
    // Asked once the text is in place: it is drawn while it loads, before the screen says which document it now holds.
    queueMicrotask(() => {
      if (this.shownKey !== key) return;
      const src = this.url(path);
      this.stage.replaceChildren(src ? mediaPlayer(kind, src, path, () => this.text()) : missingBox(kind, path));
    });
  }

  /** The description the author edits: left alone while it is being typed in, so the caret stays. */
  private syncCaption(): void {
    const text = this.text();
    if (this.caption.value !== text && document.activeElement !== this.caption) this.caption.value = text;
    this.caption.title = text;
    const open = this.dom.querySelector('.vv-media-open');
    open?.setAttribute('aria-label', text ? fill(es.media.openImage, { alt: text }) : es.media.openImageNoAlt);
    const image = open?.querySelector('img');
    if (image) image.alt = text;
  }

  /** The description and the players take their own clicks and keys; the editor never sees them. */
  stopEvent(event: Event): boolean {
    return event.target instanceof HTMLElement && event.target.closest('.vv-media-caption, .vv-media-stage') !== null;
  }

  ignoreMutation(): boolean {
    return true;
  }
}
