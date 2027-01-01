import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton, KiOption, KiSelect } from '@kimen/angular';
import { es } from '../../copy/es';
import { heldForm } from '../../state/library/held-forms';
import { NotebookStore } from '../../state/notebook/notebook.store';
import { WorkStore } from '../../state/writing/work.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import type { PartChoice } from '../../rules/notebook/entries';
import { Waits } from '../../shared/waits';

/** «Nueva entrada» of one section: a title, and for a revision the part it is about. The day is today's. */
@Component({
  selector: 'vv-notebook-new-entry',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiOption, KiSelect, Waits],
  template: `
    <form class="new-entry" (submit)="create($event)" (keydown.escape)="cancel()">
      <label class="field">
        <span class="vv-meta">{{ copy.newTitle }}</span>
        <input #title [attr.aria-label]="copy.newTitle" [value]="name()" [readOnly]="store.busy()"
          (input)="form.set({ name: title.value, about: about() })" spellcheck="false" autocorrect="off" autocapitalize="off" required />
      </label>
      @if (kind() === 'revision') {
        <ki-select [label]="copy.newAbout" size="sm" [value]="about()" [disabled]="store.busy()" (change)="chosen($event)">
          <ki-option value="">{{ copy.newAboutNone }}</ki-option>
          @for (part of parts(); track part.id) {
            <ki-option [value]="part.id">{{ part.label }}</ki-option>
          }
        </ki-select>
      }
      <div class="actions">
        <ki-button type="button" variant="primary" size="sm" [disabled]="!name().trim()" [waits]="store.busy()" (click)="create($event)">{{ copy.create }}</ki-button>
        <ki-button type="button" variant="quaternary" size="sm" [waits]="store.busy()" (click)="cancel()">{{ copy.cancel }}</ki-button>
      </div>
    </form>
  `,
  styleUrl: './notebook-new-entry.css',
})
export class NotebookNewEntry {
  readonly kind = input.required<string>();
  readonly parts = input.required<readonly PartChoice[]>();
  protected readonly store = inject(NotebookStore);
  protected readonly copy = es.notebook;
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly form = heldForm(() => `new-entry/${this.openWork.id() ?? ''}/${this.kind()}`, () => {
    const [work, kind] = [this.openWork.id() ?? '', this.kind()];
    return { name: es.unsaved.where.newEntry, show: () => this.work.openRequested(work, { form: () => this.store.showNewEntry(kind) }) };
  }, { name: '', about: '' });
  protected readonly name = computed(() => this.form().name);
  protected readonly about = computed(() => this.form().about);

  protected chosen(event: Event): void {
    this.form.set({ name: this.name(), about: (event.currentTarget as HTMLSelectElement).value });
  }

  protected cancel(): void {
    this.form.drop();
    this.store.startEntry(null);
  }

  protected async create(event: Event): Promise<void> {
    event.preventDefault();
    if (await this.store.create(this.kind(), this.name(), this.kind() === 'revision' ? this.about() || null : null)) this.form.drop();
  }
}
