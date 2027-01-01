// What is drawn over blocks whose words stay as they are (P20): a paragraph that is only a link as a card, and pictures one
// after the other together, in a carousel. Nothing of it reaches the document; with the caret in them, the words and the
// pictures show as they are, to be changed.
import { Extension } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { NodeSelection, Plugin, PluginKey, type Selection, TextSelection } from '@tiptap/pm/state';
import { Decoration, DecorationSet, type EditorView } from '@tiptap/pm/view';
import { es } from '../copy/es';
import { MEDIA, PARAGRAPH } from '../rules/writing/blocks';
import { type LinkCard, type Picture, cardOf, picturesIn, weightLine } from '../rules/writing/link-card';

export interface CardsOptions {
  /** The address a picture of the document is loaded from, or null when it may not be shown. */
  url: (path: string) => string | null;
  /** The bytes a file beside the document weighs. */
  size: (path: string) => Promise<number>;
}

interface Run {
  readonly from: number;
  readonly to: number;
}

interface LinkLine extends Run {
  readonly card: LinkCard;
}

interface Gallery extends Run {
  readonly pictures: readonly Picture[];
  /** The blocks it stands for, each to be hidden under it. */
  readonly blocks: readonly Run[];
}

/** The link of a paragraph that says one link and nothing else. */
function aloneLink(node: ProseNode): LinkCard | null {
  if (node.type.name !== PARAGRAPH || node.childCount === 0) return null;
  let href: string | null = null;
  let other = false;
  node.forEach((run) => {
    const link = run.marks.find((mark) => mark.type.name === 'link')?.attrs['href'] as string | undefined;
    if (!link || (href !== null && href !== link)) other = true;
    else href = link;
  });
  return !other && href !== null ? cardOf(node.textContent, href) : null;
}

const picture = (node: ProseNode): Picture | null =>
  node.type.name === MEDIA && node.attrs['fileKind'] === 'image' ? { alt: String(node.attrs['text']), path: String(node.attrs['path']) } : null;

/** The stretches of the document shown together: each link that stands alone and each run of pictures. */
function found(doc: ProseNode): { links: LinkLine[]; galleries: Gallery[] } {
  const links: LinkLine[] = [];
  const galleries: Gallery[] = [];
  let run: { picture: Picture; from: number; to: number }[] = [];
  const close = (): void => {
    if (run.length > 1) galleries.push({ from: run[0]!.from, to: run.at(-1)!.to, pictures: run.map((one) => one.picture), blocks: run });
    run = [];
  };
  doc.forEach((node, from) => {
    const to = from + node.nodeSize;
    const one = picture(node);
    if (one) {
      run.push({ picture: one, from, to });
      return;
    }
    close();
    const written = node.type.name === PARAGRAPH ? picturesIn(node.textBetween(0, node.content.size, '\n', '\n')) : null;
    if (written) galleries.push({ from, to, pictures: written, blocks: [{ from, to }] });
    const card = written ? null : aloneLink(node);
    if (card) links.push({ from, to, card });
  });
  close();
  return { links, galleries };
}

/** Whether the author is in a stretch: the caret inside it, or one of its blocks chosen. */
function within(selection: Selection, { from, to }: Run): boolean {
  if (selection instanceof NodeSelection) return selection.from >= from && selection.to <= to;
  return selection instanceof TextSelection && selection.from > from && selection.to < to;
}

function element<K extends keyof HTMLElementTagNameMap>(tag: K, className?: string, text?: string): HTMLElementTagNameMap[K] {
  const made = document.createElement(tag);
  if (className) made.className = className;
  if (text !== undefined) made.textContent = text;
  return made;
}

function mark(name: string): HTMLElement {
  const icon = element('ki-icon' as 'span');
  icon.setAttribute('name', name);
  icon.setAttribute('aria-hidden', 'true');
  return icon;
}

// InsertarBloques draws both in one line of 10 px of air: less than a Kimen card can take away.
function pageCard(card: Extract<LinkCard, { kind: 'page' }>): HTMLElement {
  const box = element('div', 'vv-link-card');
  const words = element('div');
  words.append(element('b', undefined, card.title), element('span', 'vv-meta', card.host));
  box.append(words, mark('bookmark'));
  return box;
}

function fileCard(card: Extract<LinkCard, { kind: 'file' }>, size: CardsOptions['size']): HTMLElement {
  const box = element('div', 'vv-file-card');
  const weight = element('span', 'vv-meta');
  box.append(mark('file-text'), element('span', 'vv-file-card-name', card.name), weight);
  // Asked a frame later: a card is drawn while the text loads, before the screen says which document it now holds.
  requestAnimationFrame(() => void size(card.path).then((bytes) => { weight.textContent = weightLine(bytes); }).catch(() => undefined));
  return box;
}

function carousel(pictures: readonly Picture[], url: CardsOptions['url']): HTMLElement {
  const box = element('ki-carousel' as 'div', 'vv-gallery');
  box.setAttribute('label', es.insert.blocks.gallery.label);
  box.append(...pictures.map((one) => {
    const item = element('ki-carousel-item' as 'div');
    const figure = element('figure');
    const image = element('img');
    image.alt = one.alt;
    requestAnimationFrame(() => {
      const src = url(one.path);
      if (src) image.src = src;
    });
    image.draggable = false;
    figure.append(image, element('figcaption', 'vv-meta', one.alt));
    item.append(figure);
    return item;
  }));
  return box;
}

/** A drawing over a stretch of the text: pressing it puts the author in the stretch, where the words or the pictures show. */
function widget(at: number, key: string, make: () => HTMLElement, enter: (view: EditorView) => Selection): Decoration {
  return Decoration.widget(at, (view) => {
    const drawn = make();
    drawn.contentEditable = 'false';
    drawn.addEventListener('mousedown', (event) => {
      // The buttons of a carousel turn it and go no further.
      if (event.composedPath().some((target) => target instanceof HTMLElement && target.tagName === 'BUTTON')) return;
      event.preventDefault();
      if (!view.editable) return;
      view.dispatch(view.state.tr.setSelection(enter(view)).scrollIntoView());
      view.focus();
    });
    return drawn;
  }, { key, side: -1, ignoreSelection: true, stopEvent: () => true });
}

function linkDecorations({ from, to, card }: LinkLine, options: CardsOptions): Decoration[] {
  const make = (): HTMLElement => (card.kind === 'page' ? pageCard(card) : fileCard(card, options.size));
  const key = `link-${from}-${JSON.stringify(card)}`;
  return [
    Decoration.node(from, to, { class: 'vv-carded' }),
    widget(from + 1, key, make, (view) => TextSelection.create(view.state.doc, to - 1)),
  ];
}

function galleryDecorations(gallery: Gallery, options: CardsOptions): Decoration[] {
  const key = `gallery-${gallery.from}-${JSON.stringify(gallery.pictures)}`;
  const enter = (view: EditorView): Selection => {
    const first = view.state.doc.nodeAt(gallery.from)!;
    return first.type.name === MEDIA ? NodeSelection.create(view.state.doc, gallery.from) : TextSelection.create(view.state.doc, gallery.to - 1);
  };
  return [
    ...gallery.blocks.map(({ from, to }) => Decoration.node(from, to, { class: 'vv-shown-together' })),
    widget(gallery.from, key, () => carousel(gallery.pictures, options.url), enter),
  ];
}

const FOCUS = new PluginKey<boolean>('vivarium-cards-focus');

export const Cards = Extension.create<CardsOptions>({
  name: 'cards',
  addOptions() {
    return { url: () => null, size: () => Promise.reject(new Error('no document')) };
  },
  addProseMirrorPlugins() {
    const options = this.options;
    const { editor } = this;
    return [
      new Plugin<boolean>({
        key: FOCUS,
        state: { init: () => false, apply: (tr, focused) => (tr.getMeta(FOCUS) as boolean | undefined) ?? focused },
        props: {
          handleDOMEvents: {
            focus: (view) => {
              view.dispatch(view.state.tr.setMeta(FOCUS, true));
              return false;
            },
            blur: (view) => {
              view.dispatch(view.state.tr.setMeta(FOCUS, false));
              return false;
            },
          },
          decorations: (state) => {
            const here = FOCUS.getState(state) === true && editor.isEditable;
            const { links, galleries } = found(state.doc);
            const away = <T extends Run>(all: T[]): T[] => (here ? all.filter((one) => !within(state.selection, one)) : all);
            return DecorationSet.create(state.doc, [
              ...away(links).flatMap((link) => linkDecorations(link, options)),
              ...away(galleries).flatMap((gallery) => galleryDecorations(gallery, options)),
            ]);
          },
        },
      }),
    ];
  },
});
