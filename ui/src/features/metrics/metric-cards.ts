import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { RootMetrics, WorkMetrics } from '../../engine/bindings';
import { chaptersOf } from '../../rules/connections';
import { dormantRoots, pairName, sentenceCount } from '../../rules/metrics';
import { statusWord } from '../../rules/phrases';
import { plannedDay } from '../../rules/planned';
import { MetricsStore } from '../../state/metrics.store';
import { WorkStore } from '../../state/work.store';
import { StoryWarnings } from '../story';
import { CrutchWords } from './crutch-words';

/** The cards of Metricas.dc.html and MetricasOficio.dc.html: what the mentions index says, and the planned deliveries. */
@Component({
  selector: 'vv-metric-cards',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CrutchWords, StoryWarnings],
  templateUrl: './metric-cards.html',
  styleUrl: './metric-cards.css',
})
export class MetricCards {
  readonly view = input.required<'roots' | 'craft'>();
  readonly report = input.required<WorkMetrics>();
  readonly rows = input.required<readonly RootMetrics[]>();
  private readonly work = inject(WorkStore);
  private readonly store = inject(MetricsStore);
  protected readonly copy = es.metrics;
  /** The flat stretches, the latest parts first, as many as fit the card. */
  protected readonly stretches = computed(() => this.report().parts
    .flatMap((part) => part.craft.flat.map((stretch) => ({ part, stretch })))
    .slice(0, 3)
    .map(({ part, stretch }) => ({
      id: part.id,
      block: stretch.block,
      first: stretch.first,
      sentences: sentenceCount(stretch.sentences),
      range: fill(this.copy.flatRange, { first: String(stretch.first), last: String(stretch.last) }),
      label: part.label,
    })));
  protected readonly crutchWords = computed(() => this.report().crutchWords);
  protected readonly planted = computed(() => this.rows().filter((row) => row.plantedAt));
  protected readonly dormant = computed(() => dormantRoots(this.rows()));
  protected readonly pairs = computed(() => this.report().pairs.filter((pair) => pair.count > 0).slice(0, 3));
  /** «Iris y Theo nunca coinciden»: two of the most named that are never named in the same branch (Metricas.dc.html). */
  protected readonly apart = computed(() => {
    const pair = this.report().pairs.find((found) => found.count === 0);
    return pair ? fill(this.copy.apart, { pair: pairName(pair) }) : null;
  });
  protected readonly deliveries = computed(() => (this.work.work()?.nodes ?? [])
    .filter((node) => node.planned)
    .map((node) => ({ id: node.id, label: node.label, day: plannedDay(node.planned ?? ''), state: node.status === 'approved' || node.status === 'scheduled' ? statusWord(node) : null })));
  protected readonly pairName = pairName;

  protected async openStretch(row: { id: string; block: number }): Promise<void> {
    await this.work.openBranch(row.id);
    const loaded = this.work.loaded();
    if (loaded?.view.id !== row.id || this.work.roots.active()) return;
    this.store.view.set(null);
    this.work.mentionDestination.set({
      loaded,
      row: { branchId: row.id, revision: loaded.revision, location: '', sentence: '', formerName: null, excerpt: null, paragraph: row.block, start: 0, end: 0 },
    });
  }

  protected openLabel(row: { label: string; first: number }): string {
    return fill(this.copy.flatOpen, { label: row.label, first: String(row.first) });
  }

  protected flatCount(count: string): string {
    return fill(this.copy.flatSame, { count });
  }

  /** «Última vez: Ep. 2 · Cap. 4»: the last group it was named in, the same unit «16 capítulos» counts in, so an eve after it does not count. */
  protected lastSeen(root: RootMetrics, missed: number): string {
    const at = root.presence.length - 1 - missed;
    // The chapter is named as every other screen names a part («18 · Anya»); the engine's own label stays the fallback.
    const chapters = chaptersOf(this.work.work()?.nodes ?? []);
    const named = chapters.length === this.report().groups.length ? chapters[at]?.short : undefined;
    // Still named in the latest text it is named in: the part's full name, as every other screen says it.
    const where = root.latest ?? named ?? this.report().groups[at] ?? root.latest ?? this.copy.emptyValue;
    return fill(this.copy.lastSeen, { where });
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
