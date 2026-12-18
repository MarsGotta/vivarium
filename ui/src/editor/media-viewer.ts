// The viewer of pictures: one quiet dialog with the picture as wide as the window allows, no bands of another colour around it, the
// arrows to the next and the previous picture when there are several, and a quiet «Cerrar el visor» that Escape does as well.
// Kimen's lightbox refuses the address the window loads the author's files from, so a ki-dialog holds the picture itself.
import { es } from '../copy/es';

/** A picture the viewer shows: where it loads from and the name it is shown under (its description, or its file's name). */
export interface ViewerItem {
  src: string;
  name: string;
}

/** The widest the dialog goes, and the room the window keeps around it. */
const WIDEST = 960;
const MARGIN = 64;
/** What the dialog's title and footer take of the window's height. */
const CHROME = 200;

interface Dialog extends HTMLElement {
  close: () => Promise<void>;
}

function made<K extends keyof HTMLElementTagNameMap>(tag: K, className?: string): HTMLElementTagNameMap[K] {
  const element = document.createElement(tag);
  if (className) element.className = className;
  return element;
}

/** The arrow that goes to the previous or the next picture. */
function arrow(side: 'previous' | 'next', go: () => void): HTMLElement {
  const button = made('ki-icon-button', `vv-viewer-${side}`);
  button.setAttribute('variant', 'secondary');
  button.setAttribute('size', 'sm');
  button.setAttribute('label', side === 'previous' ? es.media.previousImage : es.media.nextImage);
  const icon = made('ki-icon');
  icon.setAttribute('name', side === 'previous' ? 'chevron-left' : 'chevron-right');
  button.append(icon);
  button.addEventListener('click', go);
  return button;
}

/**
 * Opens the viewer on `items[start]`. Escape, «Cerrar el visor» or a click outside closes it, the arrow keys and the arrows go through the
 * pictures when there are several, and the focus goes back to `opener`, when there is one, once it is closed.
 */
export function openMediaViewer(items: readonly ViewerItem[], start = 0, opener?: HTMLElement): void {
  if (items.length === 0) return;
  let at = Math.min(Math.max(start, 0), items.length - 1);
  const dialog = made('ki-dialog', 'vv-media-viewer') as Dialog;
  dialog.setAttribute('close-label', es.media.closeViewer);
  dialog.setAttribute('close-on-backdrop', '');
  const stage = made('div', 'vv-viewer-stage');
  const image = made('img', 'vv-media-viewer-image');
  stage.append(image);
  const show = (index: number): void => {
    at = (index + items.length) % items.length;
    const item = items[at] as ViewerItem;
    dialog.setAttribute('heading', item.name);
    image.alt = item.name;
    image.src = item.src;
  };
  // The dialog is as wide as the picture fills it when the window allows: no bands, whatever shape the picture has.
  image.addEventListener('load', () => {
    const room = Math.min(WIDEST, window.innerWidth - MARGIN);
    const fitted = (window.innerHeight - CHROME) * (image.naturalWidth / Math.max(image.naturalHeight, 1));
    const width = Math.round(Math.max(Math.min(room, fitted), Math.min(360, room)));
    dialog.style.setProperty('--ki-dialog-min-width', `${width}px`);
    dialog.style.setProperty('--ki-dialog-max-width', `${width}px`);
  });
  if (items.length > 1) stage.append(arrow('previous', () => show(at - 1)), arrow('next', () => show(at + 1)));
  const close = made('ki-button', 'vv-viewer-close');
  close.setAttribute('slot', 'footer');
  close.setAttribute('variant', 'quaternary');
  close.setAttribute('size', 'sm');
  close.textContent = es.media.closeViewer;
  close.addEventListener('click', () => void dialog.close());
  dialog.addEventListener('keydown', (event) => {
    if (items.length < 2 || (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight')) return;
    event.preventDefault();
    show(at + (event.key === 'ArrowRight' ? 1 : -1));
  });
  dialog.append(stage, close);
  dialog.addEventListener('ki-close', () => {
    dialog.remove();
    opener?.focus();
  });
  show(at);
  document.body.append(dialog);
  dialog.setAttribute('open', '');
}
