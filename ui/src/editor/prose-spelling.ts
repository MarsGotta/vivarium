// The spelling check in the text: what of it has to be asked about, the words it marks and what replaces one, and the names
// that look like a root's. Only the replacement touches the words; the rest is decoration.
import type { Editor } from '@tiptap/core';
import type { Transaction } from '@tiptap/pm/state';
import type { SpellingRange } from '../engine/bindings';
import { SPELLING_KEY, SpellingChanges, type PositionedParagraph, type SpellingTarget, spellingTargets } from './spelling-marks';
import { UNKNOWN_NAME_KEY, unknownNameDecorations } from './unknown-name-marks';

/** What the screen that holds the editor does about spelling. */
export interface SpellingHooks {
  /** The phone's own menu of a marked word. On the Mac the menu of the right button takes the word itself. */
  open?: (target: SpellingTarget) => void;
  edited: (loaded?: boolean) => void;
  /** A touch screen: pressing a marked word opens the menu, as a right click does on the Mac. */
  tap?: boolean;
}

export class ProseSpelling {
  private readonly changes = new SpellingChanges();
  private underlining = true;

  constructor(private readonly editor: Editor, private readonly element: HTMLElement, private readonly hooks: SpellingHooks | undefined) {}

  /** The text changed under the marks. */
  edited(transaction: Transaction): void {
    if (!this.hooks || !transaction.changedRange()) return;
    this.changes.edited(transaction);
    this.hooks.edited();
  }

  /** Another text is shown: all of it is to be asked about. */
  loaded(): void {
    this.changes.reset();
    this.hooks?.edited(true);
  }

  /** The words the check marks right now, one entry per mark. */
  words(): string[] {
    const marks = SPELLING_KEY.getState(this.editor.state)?.decorations.find() ?? [];
    return marks.flatMap((mark) => typeof mark.spec['word'] === 'string' ? [mark.spec['word'] as string] : []);
  }

  /** Where each marked word sits, in the order of the text: the list of misspellings and where the menu of one opens. */
  targets(): SpellingTarget[] {
    return spellingTargets(this.editor.view);
  }

  /** Brings the nth marked word into view and says where it ended up, for its menu; null when there is no such mark. */
  reveal(index: number): SpellingTarget | null {
    const target = this.targets()[index];
    if (!target) return null;
    const { node } = this.editor.view.domAtPos(target.from);
    (node instanceof Element ? node : node.parentElement)?.scrollIntoView({ block: 'center' });
    return this.targets()[index] ?? target;
  }

  /** Replaces a marked word with the author's choice, as one undoable step; false when the text has moved on. */
  replace(target: SpellingTarget, text: string): boolean {
    const { state, view } = this.editor;
    if (target.to > state.doc.content.size || state.doc.textBetween(target.from, target.to) !== target.word) return false;
    view.dispatch(state.tr.insertText(text, target.from, target.to));
    view.focus();
    return true;
  }

  paragraphs(whole: boolean): { whole: boolean; paragraphs: PositionedParagraph[] } {
    return this.changes.collect(this.editor.state.doc, whole);
  }

  show(whole: boolean, paragraphs: readonly PositionedParagraph[], ranges: ReadonlyMap<string, SpellingRange[]>): number {
    const { state, view } = this.editor;
    view.dispatch(state.tr.setMeta(SPELLING_KEY, { whole, paragraphs, ranges }));
    this.changes.reset(false);
    return SPELLING_KEY.getState(this.editor.state)?.count ?? 0;
  }

  /** Underlines, dashed, the names the check says look like a root's and are not one. Only a decoration: no byte of the text changes. */
  showUnknownNames(words: readonly string[]): void {
    const { state, view } = this.editor;
    view.dispatch(state.tr.setMeta(UNKNOWN_NAME_KEY, unknownNameDecorations(state.doc, words)));
  }

  /** Whether the misspellings are underlined. They stay marked either way, for what lists them. */
  underline(on: boolean): void {
    this.underlining = on;
    this.element.classList.toggle('vv-no-underlines', !on);
  }

  underlined(): boolean {
    return this.underlining;
  }
}
