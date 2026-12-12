import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { WorkSummary } from '../../engine/bindings';
import { deliveryDay, upcomingDeliveries, type Upcoming } from '../../rules/library';
import { WorkStore } from '../../state/work.store';

/** «Próximas entregas»: every planned day of every tree, earliest first. A day that has passed looks like the others. */
@Component({
  selector: 'vv-upcoming',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './upcoming.html',
  styleUrl: './upcoming.css',
})
export class UpcomingDeliveries {
  readonly works = input.required<readonly WorkSummary[]>();
  private readonly work = inject(WorkStore);
  protected readonly copy = es.library;
  protected readonly rows = computed(() => upcomingDeliveries(this.works()));
  protected readonly day = deliveryDay;

  protected text(delivery: Upcoming): string {
    const row = fill(this.copy.upcomingRow, { work: delivery.workTitle, label: delivery.label });
    return delivery.state ? `${row} · ${delivery.state}` : row;
  }

  protected async open(delivery: Upcoming): Promise<void> {
    await this.work.openWork(delivery.workId);
    await this.work.openBranch(delivery.branchId);
  }
}
