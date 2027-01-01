import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { MigrationStore } from '../../state/bring-in/migration.store';
import { Waits } from '../../shared/waits';

/** The bar under the inventory and the plan: the way back, and the request to the AI. */
@Component({
  selector: 'vv-bring-in-footer',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Waits],
  templateUrl: './footer.html',
  styleUrl: './footer.css',
})
export class BringInFooter {
  protected readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn;
}
