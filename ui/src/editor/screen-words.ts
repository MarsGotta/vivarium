// Her words as the screen shows them, read only when she sends a message: nothing here runs while she types.
import type { Editor } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { findQuote } from '../rules/writing/find-quote';
import type { EditorWords } from '../rules/shell/screen';
import { hasWords, positionOfOffset, wordsOf } from './block-text';
import { PASSAGE_MARK } from './passage-mark';

interface Placed {
  node: ProseNode;
  pos: number;
  index: number;
}

function topBlocks(editor: Editor): Placed[] {
  const blocks: Placed[] = [];
  editor.state.doc.forEach((node, pos, index) => void blocks.push({ node, pos, index }));
  return blocks;
}

/** What scrolls the text: the nearest ancestor that does, else the window. */
function viewport(element: HTMLElement): { top: number; bottom: number } {
  for (let at: HTMLElement | null = element; at; at = at.parentElement) {
    if (/auto|scroll/.test(getComputedStyle(at).overflowY) && at.scrollHeight > at.clientHeight) return at.getBoundingClientRect();
  }
  return { top: 0, bottom: window.innerHeight };
}

/** The paragraph the caret is in when it is in sight; else the first one in sight. */
function nearWords(editor: Editor, element: HTMLElement): string | null {
  const { top, bottom } = viewport(element);
  const seen = ({ pos }: Placed): boolean => {
    const drawn = editor.view.nodeDOM(pos);
    if (!(drawn instanceof HTMLElement)) return false;
    const box = drawn.getBoundingClientRect();
    return box.bottom > top && box.top < bottom;
  };
  const blocks = topBlocks(editor).filter(({ node }) => hasWords(node) && wordsOf(node).text.trim() !== '');
  const { $head } = editor.state.selection;
  const at = $head.depth ? blocks.find((block) => block.index === $head.index(0)) : undefined;
  const block = at && seen(at) ? at : blocks.find(seen);
  return block ? wordsOf(block.node).text : null;
}

/** Null while the text is not on the screen: a Vista or a version stands in its place. */
export function editorWords(editor: Editor, element: HTMLElement): EditorWords | null {
  if (!element.getClientRects().length) return null;
  const { from, to } = editor.state.selection;
  return { selected: from < to ? editor.state.doc.textBetween(from, to, ' ') : null, near: nearWords(editor, element) };
}

/** Where the text says the words an answer quotes; null when it does not say them any more. */
function placeOf(editor: Editor, quote: string): { from: number; to: number } | null {
  const blocks = topBlocks(editor);
  const spot = findQuote(blocks.map(({ node }) => (hasWords(node) ? wordsOf(node).text : null)), quote);
  const block = spot ? blocks[spot.index] : undefined;
  if (!spot || !block) return null;
  return {
    from: positionOfOffset(block.node, block.pos, spot.start),
    to: positionOfOffset(block.node, block.pos, spot.end),
  };
}

/** Selects the words she asked for with a click and brings them into sight; false when they are not there. */
export function selectQuote(editor: Editor, quote: string): boolean {
  const place = placeOf(editor, quote);
  if (!place) return false;
  editor.commands.setTextSelection(place);
  editor.view.focus();
  editor.view.dispatch(editor.state.tr.scrollIntoView());
  return true;
}

/**
 * Marks the words and brings them into sight when the screen moves without her click: she may be typing, so nothing
 * is left selected for her next key to replace and the focus stays where she has it.
 */
export function markQuote(editor: Editor, quote: string): boolean {
  const place = placeOf(editor, quote);
  if (!place) return false;
  editor.commands.setTextSelection(place.to);
  editor.view.dispatch(editor.state.tr.setMeta(PASSAGE_MARK, place).scrollIntoView());
  return true;
}
