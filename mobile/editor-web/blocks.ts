// The block she holds with a finger (MovilLibre «Un bloque solo para ti»): the phone has no handles beside the text, so a
// press that stays still on a block of a part, while she is not writing, asks the screen for its menu. While she writes the
// press is iOS's own, which selects words.
import { placed, removeBlocks } from '../../ui/src/editor/block-ops';
import { isKept, toggleRelease } from '../../ui/src/editor/work-marks';
import type { ProseEditor } from '../../ui/src/editor/prose-editor';
import { FIXED, MEDIA } from '../../ui/src/rules/writing/blocks';
import { MARK } from '../../ui/src/rules/writing/release';
import { DRAWN } from '../../ui/src/rules/writing/rich';
import type { HeldBlock } from './protocol';

export const HOLD_MS = 500;
/** A finger that moves further than this is scrolling, not holding. */
const STILL = 8;

export function heldBlock(editor: ProseEditor, index: number, textOnly: boolean): HeldBlock | null {
  const found = placed(editor.held().doc)[index];
  if (!found) return null;
  const { node } = found;
  const silent = [FIXED, DRAWN, MEDIA].includes(node.type.name);
  const release = silent ? null : node.attrs[MARK] === 'only-me' ? 'onlyMe' : isKept(node, textOnly) ? 'kept' : 'out';
  return { index, words: node.textContent, release };
}

export function actOnBlock(editor: ProseEditor, act: 'release' | 'remove', index: number, textOnly: boolean): void {
  const state = editor.held();
  if (!placed(state.doc)[index]) return;
  const tr = act === 'remove' ? removeBlocks(state, { from: index, to: index }) : toggleRelease(state, index, textOnly);
  if (tr) editor.change(tr);
}

/** Which top-level block of the text the touched element is in. */
function indexOf(dom: HTMLElement, target: EventTarget | null): number {
  let node = target instanceof Node ? target : null;
  while (node && node.parentNode !== dom) node = node.parentNode;
  if (!node) return -1;
  return [...dom.children].filter((child) => !child.classList.contains('ProseMirror-widget')).indexOf(node as Element);
}

/** Calls `held` with the block she keeps a finger on, unless she is writing. */
export function watchHold(dom: HTMLElement, held: (index: number) => void): void {
  let timer: ReturnType<typeof setTimeout> | null = null;
  let from = { x: 0, y: 0 };
  const stop = () => {
    if (timer !== null) clearTimeout(timer);
    timer = null;
  };
  dom.addEventListener('touchstart', (event) => {
    stop();
    const [touch, second] = [...event.touches];
    const index = indexOf(dom, event.target);
    if (!touch || second || index < 0 || dom.contains(document.activeElement)) return;
    from = { x: touch.clientX, y: touch.clientY };
    timer = setTimeout(() => {
      timer = null;
      window.getSelection()?.removeAllRanges();
      held(index);
    }, HOLD_MS);
  });
  dom.addEventListener('touchmove', (event) => {
    const touch = event.touches[0];
    if (touch && Math.hypot(touch.clientX - from.x, touch.clientY - from.y) > STILL) stop();
  });
  dom.addEventListener('touchend', stop);
  dom.addEventListener('touchcancel', stop);
}
