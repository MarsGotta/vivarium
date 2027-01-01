import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { MigrationStore } from '../../state/bring-in/migration.store';
import { BringInDecisions } from './decisions';

/** Step 2: the table of what becomes what. Nothing is touched yet. */
@Component({
  selector: 'vv-plan-step',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [BringInDecisions, KiIcon],
  templateUrl: './plan-step.html',
  styleUrl: './plan-step.css',
})
export class PlanStep {
  protected readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn;
}
