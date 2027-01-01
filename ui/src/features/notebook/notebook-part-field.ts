import { ChangeDetectionStrategy, Component, input, model, output } from '@angular/core';
import { KiButton, KiIcon, KiOption, KiSelect } from '@kimen/angular';
import { es } from '../../copy/es';
import type { PartChoice } from '../../rules/notebook/entries';

/** The part a revision is about: chosen from the work's parts, and opened from here. */
@Component({
  selector: 'vv-notebook-part-field',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiOption, KiSelect],
  template: `
    <dt>{{ copy.part }}</dt>
    <dd class="part">
      <ki-select [label]="copy.part" size="sm" [value]="about()" (change)="chosen($event)">
        <ki-option value="">{{ copy.partNone }}</ki-option>
        @for (choice of parts(); track choice.id) {
          <ki-option [value]="choice.id">{{ choice.label }}</ki-option>
        }
      </ki-select>
      @if (saved() && found()) {
        <ki-button variant="quaternary" size="sm" (click)="opened.emit()"><ki-icon slot="start" name="arrow-right" />{{ copy.openPart }}</ki-button>
      } @else if (saved()) {
        <span class="vv-meta">{{ copy.partGone }}</span>
      }
    </dd>
  `,
  styleUrl: './notebook-fields.css',
})
export class NotebookPartField {
  readonly about = model('');
  readonly parts = input.required<readonly PartChoice[]>();
  /** The part the entry has saved, if any: the one the button opens. */
  readonly saved = input<string | null>(null);
  readonly opened = output<void>();
  protected readonly copy = es.notebook.entry;

  protected found(): boolean {
    return this.parts().some((part) => part.id === this.saved());
  }

  protected chosen(event: Event): void {
    this.about.set((event.currentTarget as HTMLSelectElement).value);
  }
}
