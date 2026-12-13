import { ChangeDetectionStrategy, Component, inject, input, signal } from '@angular/core';
import { KiButton, KiOption, KiSelect } from '@kimen/angular';
import { es } from '../../copy/es';
import { NotebookStore } from '../../state/notebook.store';
import type { PartChoice } from './notebook-rules';

/** «Nueva entrada» of one section: a title, and for a revision the part it is about. The day is today's. */
@Component({
  selector: 'vv-notebook-new-entry',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiOption, KiSelect],
  template: `
    <form class="new-entry" (submit)="create($event)" (keydown.escape)="store.startEntry(null)">
      <label class="field">
        <span class="vv-meta">{{ copy.newTitle }}</span>
        <input #title [attr.aria-label]="copy.newTitle" [value]="name()" [readOnly]="store.busy()"
          (input)="name.set(title.value)" spellcheck="false" autocorrect="off" autocapitalize="off" required />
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
        <ki-button type="button" variant="primary" size="sm" [disabled]="store.busy() || !name().trim()" (click)="create($event)">{{ copy.create }}</ki-button>
        <ki-button type="button" variant="quaternary" size="sm" [disabled]="store.busy()" (click)="store.startEntry(null)">{{ copy.cancel }}</ki-button>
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
  protected readonly name = signal('');
  protected readonly about = signal('');

  protected chosen(event: Event): void {
    this.about.set((event.currentTarget as HTMLSelectElement).value);
  }

  protected create(event: Event): void {
    event.preventDefault();
    void this.store.create(this.kind(), this.name(), this.kind() === 'revision' ? this.about() || null : null);
  }
}
