import type { AddRequest } from '../../../state/roots/add-to-root.store';
import type { EditorBridge } from '../../../state/writing/editor-bridge';
import type { RootStore } from '../../../state/roots/root.store';

/** The selection the card was opened for, when it is not the editor's: a press inside the card lets it go. */
let held: Range | null = null;

/** Where an end of a range can be, climbing out of the shadow trees an answer's Markdown is drawn in. */
function sourceOf(node: Node | null): HTMLElement | null {
  while (node) {
    if (node instanceof HTMLElement && node.dataset['rootSource']) return node;
    node = node instanceof ShadowRoot ? node.host : node.parentNode;
  }
  return null;
}

/** The selected range as it really is: what the document's selection says stops at a shadow tree's edge. */
function selected(): Range | null {
  const selection = window.getSelection();
  if (!selection?.rangeCount) return null;
  const shadowRoots = [...document.querySelectorAll('[data-root-source] ki-markdown')].flatMap((element) => element.shadowRoot ?? []);
  if (!shadowRoots.length || !('getComposedRanges' in selection)) return selection.getRangeAt(0);
  const [composed] = selection.getComposedRanges({ shadowRoots });
  if (!composed) return null;
  const range = document.createRange();
  range.setStart(composed.startContainer, composed.startOffset);
  range.setEnd(composed.endContainer, composed.endOffset);
  return range;
}

/** The words selected in a chat or a canon text, with where they come from. */
export function readingSelection(): AddRequest | null {
  const range = selected();
  const words = range?.toString().replace(/\s+/gu, ' ').trim();
  const source = sourceOf(range?.commonAncestorContainer ?? null);
  if (!range || !words || !source) return null;
  const box = range.getBoundingClientRect();
  return {
    words,
    from: source.dataset['rootSource'] === 'canon' ? 'canon' : 'chat',
    path: source.dataset['sourcePath'] ?? null,
    title: source.dataset['sourceTitle'] ?? null,
    anchor: { top: box.top, left: box.left, bottom: box.bottom },
  };
}

/** Keeps what is selected now, so that closing the card can put it back. */
export function hold(): void {
  held = selected();
}

/** The selection «Añadir a una raíz» takes now: a chat's or the canon's when there is one, else the open text's. */
export function currentSelection(roots: RootStore, bridge: EditorBridge): AddRequest | null {
  const reading = readingSelection();
  held = reading ? selected() : null;
  if (reading) return reading;
  return roots.active() ? null : bridge.editor?.selection.forRoot() ?? null;
}

/** Once the words are kept there is nothing left to do with them: the caret waits where they end, with no bar over the text. */
export function letGo(bridge: EditorBridge): void {
  const reading = held !== null;
  giveBack(bridge);
  if (reading) window.getSelection()?.collapseToEnd();
  else bridge.editor?.selection.drop();
}

/** Esc: back to the text, with the selection still on. */
export function giveBack(bridge: EditorBridge): void {
  if (held) {
    window.getSelection()?.setBaseAndExtent(held.startContainer, held.startOffset, held.endContainer, held.endOffset);
    held = null;
  } else {
    bridge.editor?.focusCaret();
  }
}
