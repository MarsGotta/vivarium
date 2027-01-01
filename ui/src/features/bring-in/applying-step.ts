import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiIcon, KiProgress } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { MigrationStore } from '../../state/bring-in/migration.store';

/** Step 4 while the files are converted: how far it is, and what is being done. */
@Component({
  selector: 'vv-applying-step',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiProgress],
  templateUrl: './applying-step.html',
  styleUrl: './applying-step.css',
})
export class ApplyingStep {
  protected readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn;
  protected readonly percent = computed(() => {
    const view = this.store.view();
    return view && view.total > 0 ? Math.round((view.done / view.total) * 100) : 0;
  });
  protected readonly count = computed(() => {
    const view = this.store.view();
    return fill(this.copy.applyingCount, { done: String(view?.done ?? 0), total: String(view?.total ?? 0) });
  });
}
