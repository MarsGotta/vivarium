import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { NotebookEntry } from '../../engine/bindings';
import { Markdown } from '../../shared/markdown';
import { heldForm } from '../../state/library/held-forms';
import { NotebookStore } from '../../state/notebook/notebook.store';
import { WorkStore } from '../../state/writing/work.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';

/** Where a revision's buttons lead. */
export type RevisionAct = 'versions' | 'sentence' | 'edit' | 'decision';

/** The inside of an open revision: the reason, written here, how the passage read and how it reads, and where to go from it. */
@Component({
  selector: 'vv-revision-body',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, Markdown],
  templateUrl: './revision-body.html',
  styleUrl: './notebook-pages.css',
})
export class RevisionBody {
  readonly entry = input.required<NotebookEntry>();
  readonly acted = output<RevisionAct>();
  protected readonly store = inject(NotebookStore);
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = es.notebook.pages;
  /** The reason being written; null while it is only read. */
  protected readonly form = heldForm<string | null>(() => `reason/${this.openWork.id() ?? ''}/${this.entry().id}`, () => {
    const id = this.openWork.id() ?? '';
    const entry = this.entry();
    return { name: fill(es.unsaved.where.entry, { title: entry.title }), show: () => this.work.openRequested(id, { place: { kind: 'entry', id: entry.id } }) };
  }, null);
  protected readonly editing = computed(() => this.form() !== null);
  protected readonly hasReason = computed(() => this.entry().text.trim() !== '');

  protected begin(): void {
    this.form.begin(this.entry().text);
  }

  protected write(event: Event): void {
    this.form.set((event.target as HTMLTextAreaElement).value);
  }

  protected cancel(): void {
    this.form.drop();
    this.form.set(null);
  }

  protected async save(): Promise<void> {
    const text = this.form();
    if (text !== null && (await this.store.saveReason(this.entry(), text.trim()))) this.cancel();
  }
}
