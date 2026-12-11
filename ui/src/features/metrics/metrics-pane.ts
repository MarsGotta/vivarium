import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiIcon, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { BranchStatus, RepeatedWord, RootMetrics } from '../../engine/bindings';
import { MetricsStore } from '../../state/metrics.store';
import { WorkStore } from '../../state/work.store';

@Component({
  selector: 'vv-metrics-pane',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiOption, KiSelect],
  templateUrl: './metrics-pane.html',
  styleUrl: './metrics-pane.css',
})
export class MetricsPane {
  protected readonly store = inject(MetricsStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.metrics;
  protected readonly statusMessage = computed(() => this.store.metrics.error() ? this.copy.unavailable : this.copy.loading);
  protected readonly active = computed(() => this.work.current()?.id);
  protected readonly type = signal('');
  protected readonly report = computed(() => this.store.metrics.hasValue() ? this.store.metrics.value() : null);
  protected readonly rows = computed(() => this.report()?.roots.filter((row) => !this.type() || row.typeId === this.type()) ?? []);
  protected readonly planted = computed(() => this.rows().filter((row) => row.plantedAt));
  private readonly part = computed(() => this.work.work()?.levels.at(-1));

  protected readonly craftTitle = computed(() => fill(this.copy.craftTitle, { noun: this.part()?.noun ?? this.copy.noun }));
  protected readonly craftIntro = computed(() => fill(this.copy.craftIntro, { noun: this.part()?.noun ?? this.copy.noun }));

  protected choose(event: MouseEvent, view: 'roots' | 'craft'): void {
    event.preventDefault();
    this.store.view.set(view);
  }

  protected groupLabel(): string {
    const label = this.report()?.groupLabel ?? '';
    return label ? label[0].toLocaleUpperCase('es') + label.slice(1) : this.copy.branches;
  }

  protected status(status: BranchStatus | null): string {
    if (status === 'published') return es.status.published[this.part()?.gender ?? 'feminine'];
    return status === 'draft' ? es.status.draft : '';
  }

  protected plantedCount(root: RootMetrics): string {
    const type = this.report()?.types.find((kind) => kind.id === root.typeId)?.singular ?? this.copy.root;
    return fill(this.copy.plantedCount, {
      type,
      count: String(root.count),
      unit: root.count === 1 ? this.copy.mention : this.copy.mentionsLower,
    });
  }

  protected wordLengths(lengths: readonly number[]): string {
    return lengths.join(', ');
  }

  protected repetition(words: readonly RepeatedWord[]): string {
    return words.map(({ word, count }) => fill(this.copy.repetition, { word, count: String(count) })).join(', ') || this.copy.noRepetition;
  }

  protected height(length: number): number {
    return Math.max(2, Math.min(24, length));
  }
}
