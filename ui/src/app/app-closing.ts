import { Injectable, inject } from '@angular/core';
import { Engine } from '../engine/engine.service';
import { HeldForms } from '../state/library/held-forms';
import { RootStore } from '../state/roots/root.store';
import { PracticeStore } from '../state/voice/practice.store';
import { EditorSessionStore } from '../state/writing/editor-session.store';
import { VisitStore } from '../state/writing/visit.store';

/** Closing the app: each store that has something unsaved is asked to save it, and she is asked about what could not be. */
@Injectable({ providedIn: 'root' })
export class AppClosing {
  private readonly engine = inject(Engine);
  private readonly session = inject(EditorSessionStore);
  private readonly visit = inject(VisitStore);
  private readonly roots = inject(RootStore);
  private readonly practice = inject(PracticeStore);
  private readonly forms = inject(HeldForms);
  /** The answer the app waits for, while everything is being saved to give it. */
  private closing: Promise<void> | null = null;

  /**
   * Closes the app once everything she wrote is saved, and otherwise tells it that it stays open and asks her: on the open text, when it
   * could not be saved, or on the form left half filled in, unless she has said to close without them. The app asks again while it waits,
   * and that is the same request.
   */
  close(withoutUnsaved = false): Promise<void> {
    this.closing ??= this.saveAndClose(withoutUnsaved).catch(() => 'open' as const).then(async (left) => {
      if (left !== 'closed') await this.engine.keepOpen().catch(() => undefined);
      if (left === 'text' || left === 'forms') this.forms.ask(left === 'text');
    }).finally(() => { this.closing = null; });
    return this.closing;
  }

  private async saveAndClose(withoutUnsaved: boolean): Promise<'closed' | 'text' | 'forms' | 'open'> {
    const guide = await this.visit.settleAround();
    // What holds the editor, such as the mark of a part she is publishing, ends first: the app closes then, and not only if she asks again.
    while (!this.session.editorFree()) await this.session.untilEditorFree();
    const close = async (): Promise<'closed' | 'forms'> => {
      if (!await this.forms.settle() && !withoutUnsaved) return 'forms';
      await this.engine.confirmClose();
      return 'closed';
    };
    let left: 'closed' | 'forms' | null = null;
    await this.session.settled(async () => {
      if (guide) left = await close();
    });
    if (left) return left;
    // The question about two versions of a text is on the page: closing does not answer it for her.
    if (this.session.conflict() || this.practice.conflict() || this.roots.issue() === 'conflict') return 'open';
    return withoutUnsaved ? close() : 'text';
  }
}
