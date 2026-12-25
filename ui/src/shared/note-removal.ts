import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { KiButton, KiDialog } from '@kimen/angular';
import { es, fill } from '../copy/es';
import type { NotebookEntry } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { Waits } from './waits';

/** «¿Quitar «…»?»: takes a note out of the Cuaderno. Its file goes through the engine and a copy stays in the versions. */
@Component({
  selector: 'vv-note-removal',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, Waits],
  template: `
    @if (note()) {
      <!-- The question cannot be put off: Escape closes it without taking anything out. -->
      <ki-dialog open [heading]="heading()" (ki-close)="cancel()">
        <span class="vv-meta">{{ copy.noteRemoveBody }}</span>
        @if (failed()) {
          <span class="vv-meta" role="status">{{ copy.noteRemoveFailed }}</span>
        }
        <ki-button slot="footer" variant="quaternary" size="sm" [waits]="busy()" (click)="cancel()">{{ copy.noteRemoveCancel }}</ki-button>
        <ki-button slot="footer" variant="primary" size="sm" [waits]="busy()" (click)="remove()">{{ copy.noteRemoveConfirm }}</ki-button>
      </ki-dialog>
    }
  `,
})
export class NoteRemoval {
  /** The note she is about to take out; none asks nothing. */
  readonly note = input.required<NotebookEntry | null>();
  readonly workId = input.required<string | null>();
  readonly kept = output<void>();
  readonly removed = output<NotebookEntry>();
  private readonly engine = inject(Engine);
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
      await this.engine.deleteNotebookEntry(work, note.id, note.revision);
      this.removed.emit(note);
    } catch {
      this.failed.set(true);
    } finally {
      this.busy.set(false);
    }
  }
}
