// Her words as the screen shows them, read only when she sends a message: nothing here runs while she types.
import type { Editor } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import { findQuote } from '../rules/find-quote';
import type { EditorWords } from '../rules/screen';
import { hasWords, positionOfOffset, wordsOf } from './block-text';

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

/** Selects the words an answer quotes and brings them into sight; false when the text does not say them any more. */
export function selectQuote(editor: Editor, quote: string): boolean {
  const blocks = topBlocks(editor);
  const spot = findQuote(blocks.map(({ node }) => (hasWords(node) ? wordsOf(node).text : null)), quote);
  const block = spot ? blocks[spot.index] : undefined;
  if (!spot || !block) return false;
  editor.commands.setTextSelection({
    from: positionOfOffset(block.node, block.pos, spot.start),
    to: positionOfOffset(block.node, block.pos, spot.end),
  });
  editor.view.focus();
  editor.view.dispatch(editor.state.tr.scrollIntoView());
  return true;
}
