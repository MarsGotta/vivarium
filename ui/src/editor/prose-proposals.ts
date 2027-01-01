// An accepted proposal in the text: the store has saved its splice already, and the editor shows the same change as one step to
// undo. The document remembers which saved text each step came from, so that a save after an undo can recover the source.
import type { Editor } from '@tiptap/core';
import Document from '@tiptap/extension-document';
import { closeHistory } from '@tiptap/pm/history';
import { Node as ProseNode } from '@tiptap/pm/model';
import type { EditorState } from '@tiptap/pm/state';
import { DocAttrStep } from '@tiptap/pm/transform';
import type { Block, CommentEditState, CommentPlacement, CommentRange } from '../engine/bindings';
import { toDocJson } from '../rules/writing/blocks';
import { newBlockId } from '../rules/ids';
import { positionOf } from './comment-marks';

const CHECKPOINT = 'commentCheckpoint';
export const ProseDocument = Document.extend({
  addAttributes: () => ({ [CHECKPOINT]: { default: null, rendered: false } }),
});

/** What an accepted splice asks of the editor that holds the text. */
export interface SplicedText {
  /** Makes an edit that is not the author's. */
  quietly: (edit: () => void) => void;
  load: (blocks: readonly Block[]) => void;
  /** The file holds `blocks`, which the text already shows. */
  spliced: (blocks: readonly Block[]) => void;
  placements: () => CommentPlacement[];
}

export class ProseProposals {
  constructor(private readonly editor: Editor, private readonly text: SplicedText) {}

  /** What a save says of the proposals: where the comments stand now and which accepted text this one comes from. */
  review(): CommentEditState {
    const checkpoint: unknown = this.editor.state.doc.attrs[CHECKPOINT];
    return { placements: this.text.placements(), checkpoint: typeof checkpoint === 'string' ? checkpoint : null };
  }

  /** Mirrors one accepted splice as one history transaction; the store already saved it. */
  apply(blocks: readonly Block[], replaced: readonly CommentRange[], before: string, after: string): void {
    const { state, view } = this.editor;
    const next = ProseNode.fromJSON(this.editor.schema, toDocJson(blocks, newBlockId));
    // An acceptance that only changes the Markdown source (`_luz_` for `*luz*`) leaves the text the editor shows as it is:
    // it still gets its step, so that undo takes the source back.
    const sameText = state.doc.content.eq(next.content);
    const tr = sameText ? null : commentTransaction(state, next, replaced);
    if (!sameText && (!tr || !tr.doc.content.eq(next.content))) {
      this.text.load(blocks);
      view.focus();
      return;
    }
    this.text.quietly(() => {
      // The change and its checkpoint are undone together. Saving can recover the source even
      // when several undo steps or more typing happen before the next autosave.
      view.dispatch(state.tr.step(new DocAttrStep(CHECKPOINT, before)).setMeta('addToHistory', false));
      const accepted = closeHistory(this.editor.state.tr);
      for (const step of tr?.steps ?? []) accepted.step(step);
      view.dispatch(accepted.step(new DocAttrStep(CHECKPOINT, after)));
      view.dispatch(closeHistory(this.editor.state.tr));
    });
    this.text.spliced(blocks);
    view.focus();
  }
}

function commentTransaction(state: EditorState, next: ProseNode, replaced: readonly CommentRange[]) {
  const first = replaced[0];
  const last = replaced.at(-1);
  if (!first || !last) return null;
  const { doc } = state;
  const start = positionOf(doc, first.blockId, first.start);
  const end = positionOf(doc, last.blockId, last.end);
  if (start === null || end === null) return null;
  const delta = next.content.size - doc.content.size;
  const replacementEnd = end + delta;
  if (replacementEnd >= start) {
    const splice = state.tr.replace(start, end, next.slice(start, replacementEnd));
    if (splice.doc.content.eq(next.content)) return splice;
  }
  // When the splice also changes paragraph structure, widen it only as far as the nodes differ.
  // Keep the accepted occurrence inside the step even when identical text makes the diff shorter.
  const diffStart = doc.content.findDiffStart(next.content);
  const diffEnd = doc.content.findDiffEnd(next.content);
  if (diffStart === null || !diffEnd) return null;
  const from = Math.min(start, diffStart);
  const to = Math.max(end, diffEnd.a, from - delta);
  return state.tr.replace(from, to, next.slice(from, to + delta));
}
