// The slips of the norm in the text: drawn over it, told in their own sentence, and fixed as one step to undo.
import type { Editor } from '@tiptap/core';
import { closeHistory } from '@tiptap/pm/history';
import { DecorationSet } from '@tiptap/pm/view';
import type { CommentPlacement, NormSlip } from '../engine/bindings';
import type { PassagePiece } from '../rules/writing/passage';
import { COMMENT_KEY, mapAnchor, placementsOf } from './comment-marks';
import { NORM_KEY, fixTransaction, normDecorations } from './norm-marks';
import { normPassage, spelledPassage } from './slip-passage';
import type { SpellingTarget } from './spelling-marks';

/** What a fix asks of the editor that holds the text. */
export interface FixedText {
  /** Makes an edit that is not the author's. */
  quietly: (edit: () => void) => void;
  /** The file already holds the text as it is now. */
  held: () => void;
}

export class ProseNorm {
  constructor(private readonly editor: Editor, private readonly element: HTMLElement, private readonly text: FixedText) {}

  /** Draws a check's slips as wavy underlines, and `current`, a slip or a marked word, apart and in view. A decoration, not an edit: nothing is saved or undone. */
  mark(slips: readonly NormSlip[], current: NormSlip | SpellingTarget | null = null): void {
    const set = normDecorations(this.editor.state.doc, slips, current);
    this.editor.view.dispatch(this.editor.state.tr.setMeta(NORM_KEY, set));
    if (current !== null) this.element.querySelector('.vv-norm-current')?.scrollIntoView({ block: 'center' });
  }

  /** Takes the underlines away. */
  clear(): void {
    this.editor.view.dispatch(this.editor.state.tr.setMeta(NORM_KEY, DecorationSet.empty));
  }

  /** The sentence of a slip, with what its fix takes out and puts in. */
  passage(slip: NormSlip): PassagePiece[] | null {
    return normPassage(this.editor.state.doc, slip);
  }

  /** The sentence of a marked word, with a correction in its place. */
  spelledPassage(target: SpellingTarget, correction: string): PassagePiece[] | null {
    return spelledPassage(this.editor.state.doc, target, correction);
  }

  /** Where the comments would stand once these slips are fixed. */
  commentPlacements(slips: readonly NormSlip[]): CommentPlacement[] {
    const { state } = this.editor;
    const anchors = COMMENT_KEY.getState(state)?.anchors ?? [];
    if (!anchors.length) return [];
    const tr = fixTransaction(state, slips);
    return placementsOf(tr.doc, anchors.map((anchor) => mapAnchor(anchor, tr)));
  }

  /** Applies a fix as one undo step. What the norm changes is in the file already, so by itself it is not a new edit to save;
   * the corrected `words` are the editor's own, and with them the change is saved as typing is.
   * The undo group is closed right after so a later keystroke starts its own — one undo never takes
   * back what the author typed after a fix. */
  applyFix(slips: readonly NormSlip[], words: readonly { target: SpellingTarget; correction: string }[] = []): void {
    const { state } = this.editor;
    const said = words.filter(({ target }) => target.to <= state.doc.content.size && state.doc.textBetween(target.from, target.to) === target.word);
    const tr = fixTransaction(state, slips, said.map(({ target, correction }) => ({ from: target.from, to: target.to, text: correction })));
    const apply = (): void => this.editor.view.dispatch(tr.setMeta(NORM_KEY, DecorationSet.empty));
    if (said.length === 0) this.text.quietly(apply);
    else apply();
    this.text.quietly(() => this.editor.view.dispatch(closeHistory(this.editor.state.tr)));
    if (!said.length) this.text.held();
    // The fix button is gone now; give the editor the focus back so the author's Command-Z reaches
    // its undo handler instead of falling on whatever held the button.
    this.editor.view.focus();
  }
}
