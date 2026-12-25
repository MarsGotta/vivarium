import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { Waits } from '../../shared/waits';

/** What the author can do with the changes of an open entry: save them or let them go; once saved, it says so. */
@Component({
  selector: 'vv-notebook-entry-actions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Waits],
  template: `
    @if (dirty()) {
      <ki-button variant="primary" size="sm" [waits]="busy()" (click)="save.emit()">{{ copy.save }}</ki-button>
      <ki-button variant="quaternary" size="sm" [waits]="busy()" (click)="discard.emit()">{{ copy.discard }}</ki-button>
    }
    @if (saved()) {
      <span class="vv-meta" role="status">{{ copy.saved }}</span>
    }
  `,
  styles: `
    :host {
      display: flex;
      align-items: center;
      gap: 6px;
    }
  `,
})
export class NotebookEntryActions {
  readonly dirty = input(false);
  readonly busy = input(false);
  readonly saved = input(false);
  readonly save = output<void>();
  readonly discard = output<void>();
  protected readonly copy = es.notebook.entry;
}
