import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { MigrationStore } from '../../state/bring-in/migration.store';
import { BringIn } from './bring-in';

/** «Traer un árbol existente», over the window while it is open. Its code is no part of the start: it is read once the app is idle. */
@Component({
  selector: 'vv-bring-in-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [BringIn],
  template: `
    @defer (when store.open(); prefetch on idle) {
      @if (store.open()) { <vv-bring-in /> }
    }
  `,
  styles: ':host { display: contents; }',
})
export class BringInView {
  protected readonly store = inject(MigrationStore);
}
