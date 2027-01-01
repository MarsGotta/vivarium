import { ChangeDetectionStrategy, Component, inject, input, output } from '@angular/core';
import { KiAlert, KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { NotebookStore } from '../../state/notebook/notebook.store';

/** What an open entry says besides its fields: that it still lives as a root, or that a save did not go through. */
@Component({
  selector: 'vv-notebook-notices',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton],
  template: `
    @if (legacy()) {
      <p class="vv-meta">{{ copy.legacy }}</p>
    }
    @if (store.issue() === 'save') {
      <ki-alert tone="danger" [heading]="copy.saveFailed"></ki-alert>
    } @else if (store.issue() === 'conflict') {
      <ki-alert tone="warning" [heading]="copy.conflict">
        <ki-button slot="actions" variant="quaternary" size="sm" (click)="discarded.emit()">{{ copy.discard }}</ki-button>
      </ki-alert>
    }
  `,
  styles: ':host { display: contents; } p { margin: 0; }',
})
export class NotebookNotices {
  readonly legacy = input(false);
  readonly discarded = output<void>();
  protected readonly store = inject(NotebookStore);
  protected readonly copy = es.notebook.entry;
}
