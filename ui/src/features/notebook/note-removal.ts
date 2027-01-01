import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { NotebookEntry } from '../../engine/bindings';
import { QuestionDialog } from '../../shared/question-dialog';
import { NotebookStore } from '../../state/notebook/notebook.store';

/** «¿Quitar «…»?»: takes a note out of the Cuaderno. Its file goes through the engine and a copy stays in the versions. */
@Component({
  selector: 'vv-note-removal',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [QuestionDialog],
  template: `
    @if (note()) {
      <!-- The question cannot be put off: Escape closes it without taking anything out. -->
      <vv-question-dialog [heading]="heading()" [cancel]="copy.noteRemoveCancel" [confirm]="copy.noteRemoveConfirm" [busy]="busy()"
        [cancelWaits]="busy()" (kept)="cancel()" (confirmed)="remove()">
        <span class="vv-meta">{{ copy.noteRemoveBody }}</span>
        @if (failed()) {
          <span class="vv-meta" role="status">{{ copy.noteRemoveFailed }}</span>
        }
      </vv-question-dialog>
    }
  `,
})
export class NoteRemoval {
  /** The note she is about to take out; none asks nothing. */
  readonly note = input.required<NotebookEntry | null>();
  readonly workId = input.required<string | null>();
  readonly kept = output<void>();
  readonly removed = output<NotebookEntry>();
  private readonly notebook = inject(NotebookStore);
  protected readonly copy = es.whoKnows;
  protected readonly busy = signal(false);
  protected readonly failed = signal(false);
  protected readonly heading = computed(() => fill(this.copy.noteRemoveTitle, { title: this.note()?.title ?? '' }));

  protected cancel(): void {
    if (this.busy()) return;
    this.failed.set(false);
    this.kept.emit();
  }

  protected async remove(): Promise<void> {
    const [work, note] = [this.workId(), this.note()];
    if (!work || !note || this.busy()) return;
    this.busy.set(true);
    this.failed.set(false);
    try {
      await this.notebook.takeOut(work, note);
      this.removed.emit(note);
    } catch {
      this.failed.set(true);
    } finally {
      this.busy.set(false);
    }
  }
}
