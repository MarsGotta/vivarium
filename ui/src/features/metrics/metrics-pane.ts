import { ChangeDetectionStrategy, Component, computed, inject, signal } from '@angular/core';
import { KiEmptyState, KiIcon, KiOption, KiSelect } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { BranchStatus, CraftRow } from '../../engine/bindings';
import { flatNote, groupSpanLabel, repeated } from '../../rules/metrics';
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
  /** The kinds the page lists: people and things, never the relationships (their scenes are counted on their own pages and in «Quién coincide con quién»). */
  protected readonly types = computed(() => this.report()?.types.filter((kind) => !kind.relation) ?? []);
  /** Whether the work has any root the page lists, named or not. */
  private readonly listed = computed(() => this.report()?.roots.some((root) => this.types().some((kind) => kind.id === root.typeId)) ?? false);
  /**
   * The roots the text names, of the type chosen, in the order the engine lists the types (people first, then each type's rank in its kit, as Metricas.dc.html draws it) and the most named
   * first within each: one it never names has no strip to show (Metricas.dc.html).
   */
  protected readonly hasRoots = this.listed;
  protected readonly rows = computed(() => {
    const report = this.report();
    if (!report) return [];
    const listed = this.types();
    const order = (typeId: string): number => listed.findIndex((kind) => kind.id === typeId);
    return report.roots
      .filter((row) => row.count > 0 && order(row.typeId) >= 0 && (!this.type() || row.typeId === this.type()))
      .sort((a, b) => order(a.typeId) - order(b.typeId) || b.count - a.count || a.name.localeCompare(b.name, 'es'));
  });
  private readonly part = computed(() => this.work.work()?.types.find((kind) => kind.publishable && kind.numbering !== 'none') ?? this.work.work()?.types.find((kind) => kind.publishable));

  protected readonly craftTitle = computed(() => fill(this.copy.craftTitle, { noun: this.part()?.noun ?? this.copy.noun }));
  protected readonly craftIntro = computed(() => fill(this.copy.craftIntro, { noun: this.part()?.noun ?? this.copy.noun }));

  protected choose(event: MouseEvent, view: 'roots' | 'craft'): void {
    event.preventDefault();
    this.store.view.set(view);
  }

  /** «Capítulos 1 a 14 (Ep. 1 a 3)»: which groups the strip of each root runs through, as Metricas.dc.html heads it. */
  protected groupLabel(): string {
    const report = this.report();
    const label = report?.groupLabel ?? '';
    const groups = label ? label[0].toLocaleUpperCase('es') + label.slice(1) : this.copy.branches;
    return report?.groupSpan ? groupSpanLabel(groups, report.groupSpan) : groups;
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
