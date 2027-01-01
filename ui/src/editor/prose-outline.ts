// The words of the text that name a branch of the outline: what is asked about, the underlines and the one under the caret.
import type { Editor } from '@tiptap/core';
import { OUTLINE_KEY, type BlockLink, type TextBlock, outlineDecorations, textBlocks } from './outline-marks';

export class ProseOutline {
  constructor(private readonly editor: Editor) {}

  /** The text of every block that holds any, for the engine to say which words of it name a branch. */
  texts(): TextBlock[] {
    return textBlocks(this.editor.state.doc);
  }

  /** Underlines the words that name a branch; nothing of it reaches the document. */
  show(blocks: readonly TextBlock[], links: readonly (readonly BlockLink[])[]): void {
    const { state, view } = this.editor;
    view.dispatch(state.tr.setMeta(OUTLINE_KEY, outlineDecorations(state.doc, blocks, links)));
  }

  /** The link of the outline the caret sits in, when the selection is only a caret. */
  linkAtCaret(): HTMLElement | null {
    const { selection } = this.editor.state;
    if (!selection.empty || !this.editor.isFocused) return null;
    const { node } = this.editor.view.domAtPos(selection.head);
    const element = node instanceof Element ? node : node.parentElement;
    return element?.closest<HTMLElement>('[data-outline-target]') ?? null;
  }
}
