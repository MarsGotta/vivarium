import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { MigrationStore } from '../../state/bring-in/migration.store';
import { StoppedCard } from './stopped-card';

/** The conversions a closed Vivarium left halfway, each with its resume and undo. */
@Component({
  selector: 'vv-stopped-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [StoppedCard],
  host: { style: 'display: contents' },
  template: `
    @for (offer of migration.stopped(); track offer.folder) {
      <vv-stopped-card [done]="offer.done" [total]="offer.total" [at]="offer.at" [busy]="migration.busy()"
        (resumed)="migration.resume(offer.folder)" (undone)="migration.undo(offer.folder)" />
    }
  `,
})
export class StoppedList {
  protected readonly migration = inject(MigrationStore);
}
