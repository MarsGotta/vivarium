import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiAlert } from '@kimen/angular';
import { es } from '../../copy/es';
import { MigrationStore } from '../../state/bring-in/migration.store';

/** Why the conversion could not go on, when it could not. */
@Component({
  selector: 'vv-bring-in-problem',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert],
  templateUrl: './problem.html',
  styles: ':host { display: contents; }',
})
export class BringInProblem {
  private readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn;
  protected readonly text = computed(() => {
    const problem = this.store.problem() ?? this.store.view()?.problem ?? null;
    return problem ? this.copy.problems[problem] : null;
  });
}
