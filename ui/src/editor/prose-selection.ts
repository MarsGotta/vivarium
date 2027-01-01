// What she has selected and where she is: told to the team, to the roots and to the chat, and marked for them in the text.
import type { Editor } from '@tiptap/core';
import type { Node as ProseNode } from '@tiptap/pm/model';
import type { CommentRange } from '../engine/bindings';
import { BLOCK_ID } from '../rules/writing/blocks';
import { tidyRanges } from '../rules/writing/quote';
import type { EditorWords } from '../rules/shell/screen';
import { hasWords, wordsOf } from './block-text';
import { CHAT_SELECTION } from './chat-selection';
import { positionOf, rangesOf } from './comment-marks';
import { type RootMark, type RootSelection, rootSelection, showRootMarks } from './root-marks';
import { editorWords, markQuote, selectQuote } from './screen-words';

export class ProseSelection {
  constructor(private readonly editor: Editor, private readonly element: HTMLElement) {}

  /** Her words on the screen, for the team: what she has selected and where she is. */
  onScreen(): EditorWords | null {
    return editorWords(this.editor, this.element);
  }

  /** Takes her to a quote: selected at her click; only marked when the screen moves `byItself`. */
  goToQuote(quote: string, byItself: boolean): boolean {
    return byItself ? markQuote(this.editor, quote) : selectQuote(this.editor, quote);
  }

  /** Whether some words are selected. */
  has(): boolean {
    return !this.editor.state.selection.empty;
  }

  /** Where the selection begins on the screen, and how far down it ends. */
  point(): { top: number; left: number; bottom: number } | null {
    const { from, to } = this.editor.state.selection;
    if (from >= to) return null;
    const { top, left } = this.editor.view.coordsAtPos(from);
    return { top, left, bottom: this.editor.view.coordsAtPos(to, -1).bottom };
  }

  /** The words selected are let go, with the caret where they end. */
  drop(): void {
    this.editor.commands.setTextSelection(this.editor.state.selection.to);
  }

  /** What is selected, for «Añadir a una raíz»; a protected text gives it too. */
  forRoot(): RootSelection | null {
    return rootSelection(this.editor, BLOCK_ID);
  }

  showRootMarks(marks: readonly RootMark[]): void {
    showRootMarks(this.editor, marks);
  }

  forReview(): CommentRange[] | null {
    const { doc, selection } = this.editor.state;
    return selection.empty ? null : rangesOf(doc, selection.from, selection.to);
  }

  /** Keeps what a question to the chat quotes marked in the text. */
  showQuoted(ranges: readonly CommentRange[]): void {
    const { state, view } = this.editor;
    const first = ranges[0];
    const last = ranges.at(-1);
    const from = first ? positionOf(state.doc, first.blockId, first.start) : null;
    const to = last ? positionOf(state.doc, last.blockId, last.end) : null;
    const bounds = from !== null && to !== null && from < to ? { from, to } : null;
    view.dispatch(state.tr.setMeta(CHAT_SELECTION, bounds));
  }

  /** The ranges a question to the chat quotes: without the stray edges the composer takes off its quote, so the highlight matches it. */
  tidyQuoted(ranges: CommentRange[]): CommentRange[] {
    const { doc } = this.editor.state;
    return tidyRanges(ranges, (id) => textOfBlock(doc, id));
  }
}

/** The text of the top-level block with this id. */
function textOfBlock(doc: ProseNode, blockId: string): string {
  let text = '';
  doc.forEach((node) => {
    if (node.attrs[BLOCK_ID] === blockId) text = hasWords(node) ? wordsOf(node).text : node.textContent;
  });
  return text;
}
