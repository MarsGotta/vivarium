import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiAlert, KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { NotebookStore } from '../../state/notebook/notebook.store';

/**
 * Says over the page that the Cuaderno could not be read, over whatever was read before and with the way to try again,
 * or that an entry could not be created.
 */
@Component({
  selector: 'vv-notebook-failed',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton],
  template: `
    @if (store.data.error()) {
      <ki-alert tone="danger" [heading]="copy.loadFailed">
        <ki-button slot="actions" variant="quaternary" size="sm" (click)="store.reload()">{{ copy.retry }}</ki-button>
      </ki-alert>
    }
    @if (store.issue() === 'create') {
      <ki-alert tone="danger" [heading]="copy.createFailed"></ki-alert>
    }
  `,
  styles: ':host { display: contents; }',
})
export class NotebookFailed {
  protected readonly store = inject(NotebookStore);
  protected readonly copy = es.notebook;
}
