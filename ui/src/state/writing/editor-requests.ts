import { Injectable, Injector, afterNextRender, effect, inject, untracked } from '@angular/core';
import { ChatStore } from '../team/chat.store';
import { EditorBridge } from './editor-bridge';
import { EditorSessionStore } from './editor-session.store';
import { WorkStore } from './work.store';

/**
 * What other screens ask of the editor on screen: the caret, a mention or some words to be taken to, and the words the
 * chat quotes, marked over the text. Each pane has its own, which listens for as long as the pane lives.
 */
@Injectable()
export class EditorRequests {
  private readonly bridge = inject(EditorBridge);
  private readonly session = inject(EditorSessionStore);
  private readonly work = inject(WorkStore);
  private readonly chat = inject(ChatStore);
  private readonly injector = inject(Injector);
  private focused = 0;

  /** Called where the pane is made. `ready` says that the editor holds its text; `covered`, that the text is not on screen. */
  follow(ready: () => boolean, covered: () => boolean): void {
    effect(() => {
      const serial = this.session.focusSerial();
      untracked(() => this.focus(serial, covered));
    });
    effect(() => {
      const ranges = this.chat.quotedRanges();
      if (ready()) this.bridge.editor?.selection.showQuoted(ranges);
    });
    this.followMention(ready);
    this.followQuote(ready);
    this.followErrand(ready);
  }

  private followErrand(ready: () => boolean): void {
    effect(() => {
      const errand = this.work.editorErrand();
      if (!ready() || !errand || errand.branchId !== this.session.loaded()?.view.id) return;
      untracked(() => {
        this.work.errandTaken();
        // What stood over the text is gone once the screen is drawn again: the editor can take the caret then.
        afterNextRender(() => {
          const editor = this.bridge.editor;
          if (editor) errand.run(editor);
        }, { injector: this.injector });
      });
    });
  }

  private focus(serial: number, covered: () => boolean): void {
    if (serial <= this.focused) return;
    this.focused = serial;
    // The text under a document's Vista is not on screen: the caret waits there until the author shows it.
    afterNextRender(() => {
      if (!covered()) this.bridge.editor?.focus();
    }, { injector: this.injector });
  }

  private followMention(ready: () => boolean): void {
    effect(() => {
      const to = this.work.mentionDestination();
      if (ready() && to && to.loaded === this.session.loaded()) {
        untracked(() => this.bridge.editor?.mentions.goTo(to.row));
        this.work.mentionReached();
      }
    });
  }

  private followQuote(ready: () => boolean): void {
    effect(() => {
      const to = this.work.quoteDestination();
      if (!ready() || !to || to.loaded !== this.session.loaded()) return;
      untracked(() => {
        const editor = this.bridge.editor;
        if (editor && !editor.selection.goToQuote(to.quote, to.byItself)) to.missed();
        this.work.quoteReached();
      });
    });
  }
}
