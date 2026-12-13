import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiEmptyState, KiIcon, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { BranchStatus, CraftRow } from '../../engine/bindings';
import { flatNote, repeated } from '../../rules/metrics';
import { MetricsStore } from '../../state/metrics.store';
import { WorkStore } from '../../state/work.store';
import { MetricCards } from './metric-cards';

@Component({
  selector: 'vv-metrics-pane',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiEmptyState, KiIcon, KiOption, KiSelect, MetricCards],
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
  private readonly part = computed(() => this.work.work()?.types.find((kind) => kind.publishable && kind.numbering !== 'none') ?? this.work.work()?.types.find((kind) => kind.publishable));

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
    const gender = this.part()?.gender ?? 'feminine';
    if (status === 'approved') return es.state.approved[gender];
    if (status === 'scheduled') return es.state.scheduled[gender];
    return status === 'draft' ? es.status.draft : '';
  }

  protected wordLengths(lengths: readonly number[]): string {
    return lengths.join(', ');
  }

  protected rhythmNote(part: CraftRow): string {
    return flatNote(part.craft.flat, part.craft.rhythm.length) ?? this.copy.rhythmLabel;
  }

  protected repetition(part: CraftRow): string {
    return repeated(part.craft.crutch, part.craft.repeats).map(({ word, count }) => fill(this.copy.repetition, { word, count: String(count) })).join(', ') || this.copy.noRepetition;
  }

  protected height(length: number): number {
    return Math.max(2, Math.min(24, length));
  }
}
