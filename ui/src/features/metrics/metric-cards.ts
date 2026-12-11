import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { RootMetrics, WorkMetrics } from '../../engine/bindings';
import { dormantRoots, pairName } from '../../rules/metrics';
import { plannedDay } from '../../rules/planned';
import { WorkStore } from '../../state/work.store';

/** The cards of Metricas.dc.html and MetricasOficio.dc.html: what the mentions index says, and the planned deliveries. */
@Component({
  selector: 'vv-metric-cards',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './metric-cards.html',
  styleUrl: './metric-cards.css',
})
export class MetricCards {
  readonly view = input.required<'roots' | 'craft'>();
  readonly report = input.required<WorkMetrics>();
  readonly rows = input.required<readonly RootMetrics[]>();
  private readonly work = inject(WorkStore);
  protected readonly copy = es.metrics;
  protected readonly planted = computed(() => this.rows().filter((row) => row.plantedAt));
  protected readonly dormant = computed(() => dormantRoots(this.rows()));
  protected readonly pairs = computed(() => this.report().pairs.slice(0, 3));
  protected readonly deliveries = computed(() => (this.work.work()?.nodes ?? [])
    .filter((node) => node.planned)
    .map((node) => ({ id: node.id, label: node.label, day: plannedDay(node.planned ?? '') })));
  protected readonly pairName = pairName;

  protected lastSeen(root: RootMetrics): string {
    return fill(this.copy.lastSeen, { where: root.latest ?? this.copy.emptyValue });
  }

  protected dormantSince(missed: number): string {
    return fill(this.copy.dormantSince, { count: String(missed), groups: (this.report().groupLabel || this.copy.branches).toLocaleLowerCase('es') });
  }

  protected together(count: number): string {
    return fill(this.copy.togetherIn, { count: String(count) });
  }

  protected plantedCount(root: RootMetrics): string {
    const type = this.report().types.find((kind) => kind.id === root.typeId)?.singular ?? this.copy.root;
    return fill(this.copy.plantedCount, {
      type,
      count: String(root.count),
      unit: root.count === 1 ? this.copy.mention : this.copy.mentionsLower,
    });
  }
}
