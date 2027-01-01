// The comments on the text: where the panel's saved ones stand, which is open, and what a new one would be about. They are
// decorations: nothing of them is in the document.
import type { Editor } from '@tiptap/core';
import type { CommentCard, CommentPlacement, CommentRange } from '../engine/bindings';
import { COMMENT_KEY, placementsOf, quoteIn, rangesOf, readAnchors } from './comment-marks';

export class ProseComments {
  constructor(private readonly editor: Editor) {}

  /** Places the panel's saved comments without adding editor marks or an undo step. */
  show(cards: readonly CommentCard[], active: string | null): void {
    const { state, view } = this.editor;
    const anchors = readAnchors(state.doc, cards);
    view.dispatch(state.tr.setMeta(COMMENT_KEY, { anchors, active }));
  }

  activate(id: string | null): void {
    const { state, view } = this.editor;
    const marks = COMMENT_KEY.getState(state);
    if (marks) view.dispatch(state.tr.setMeta(COMMENT_KEY, { ...marks, active: id }));
  }

  placements(): CommentPlacement[] {
    const { state } = this.editor;
    return placementsOf(state.doc, COMMENT_KEY.getState(state)?.anchors ?? []);
  }

  /** What is selected, as a comment on it would hold it, and where it is on the screen; null when there is nothing to comment. */
  selection(): { ranges: CommentRange[]; quote: string; top: number; left: number; bottom: number } | null {
    if (!this.editor.isEditable) return null;
    const { doc, selection } = this.editor.state;
    const { from, to } = selection;
    const ranges = rangesOf(doc, from, to);
    if (!ranges.length) return null;
    const point = this.editor.view.coordsAtPos(from);
    return { ranges, quote: quoteIn(doc, from, to), top: point.top, left: point.left, bottom: this.editor.view.coordsAtPos(to).bottom };
  }
}
