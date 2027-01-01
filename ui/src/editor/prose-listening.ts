// Listening to the text: its sentences, the marks of the one being read and keeping that one above the player. Decorations
// only: nothing of it reaches the document.
import type { Editor } from '@tiptap/core';
import { LISTEN_KEY, type ListenMarksState, type Sentence, hasListenText, sentencesOf } from './listen-marks';

/** What the screen that holds the editor does while its text is listened to. */
export interface ListenHooks {
  reset: () => void;
  edited: () => void;
  jump: (position: number, fixedOffset?: number) => void;
  viewport: () => { scroller: HTMLElement; player: Element | null };
}

export class ProseListening {
  constructor(private readonly editor: Editor, private readonly element: HTMLElement, private readonly hooks: ListenHooks | undefined) {}

  marks(): ReturnType<typeof LISTEN_KEY.getState> {
    return LISTEN_KEY.getState(this.editor.state) ?? null;
  }

  show(marks: ListenMarksState | null): void {
    this.editor.view.dispatch(this.editor.state.tr.setMeta(LISTEN_KEY, marks));
  }

  hasText(): boolean {
    return hasListenText(this.editor.state.doc);
  }

  sentences(selection = this.marks()?.selection ?? null): Sentence[] {
    return sentencesOf(this.editor.state.doc, selection);
  }

  /** The stretch to read when she asks for what she has selected; null with only a caret. */
  selection(): { from: number; to: number } | null {
    const { from, to } = this.editor.state.selection;
    return from < to ? { from, to } : null;
  }

  /** Scrolls the sentence being read into sight, unless she is writing. */
  reveal(): void {
    if (this.editor.view.hasFocus()) return;
    const targets = this.hooks?.viewport();
    if (!targets?.player) return;
    const { scroller, player } = targets;
    const marked = Array.from(this.element.querySelectorAll('.vv-reading'), (node) => Array.from(node.getClientRects())).flat();
    if (!marked.length) return;
    const viewport = scroller.getBoundingClientRect();
    const top = Math.min(...marked.map((rect) => rect.top));
    const bottom = Math.max(...marked.map((rect) => rect.bottom));
    const visibleBottom = Math.min(viewport.bottom, player.getBoundingClientRect().top);
    if (top < viewport.top || bottom - top > visibleBottom - viewport.top) {
      scroller.scrollTop += top - viewport.top;
    } else if (bottom > visibleBottom) {
      scroller.scrollTop += Math.ceil(bottom - visibleBottom);
    }
  }
}
