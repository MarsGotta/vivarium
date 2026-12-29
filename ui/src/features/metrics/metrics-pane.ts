import { ChangeDetectionStrategy, Component, computed, inject, output } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { type PartTarget, type PartWords, firstOf } from '../../rules/metrics-board';
import { MetricsStore } from '../../state/metrics.store';
import { PartNotesStore } from '../../state/part-notes.store';
import { WorkStore } from '../../state/work.store';
import { NamedEarly } from '../../shared/named-early';
import { Wait } from '../../shared/wait';
import { MetricsStory } from './story';
import { MetricsWriting } from './writing';

/** Métricas: «La historia» and «La escritura», and what stands for them while there is nothing to draw. */
@Component({
  selector: 'vv-metrics-pane',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, MetricsStory, MetricsWriting, NamedEarly, Wait],
  providers: [PartNotesStore],
  templateUrl: './metrics-pane.html',
  styleUrl: './metrics-pane.css',
})
export class MetricsPane {
  readonly openRoot = output<string>();
  readonly openPart = output<PartTarget>();
  readonly openOutline = output<void>();
  protected readonly store = inject(MetricsStore);
  private readonly work = inject(WorkStore);
  protected readonly copy = es.board;
  protected readonly unavailable = es.metrics.unavailable;
  protected readonly report = computed(() => (this.store.metrics.hasValue() ? this.store.metrics.value() : null));
  /** The words of the kit for what is written. */
  protected readonly words = computed<PartWords>(() => {
    const types = this.work.work()?.types ?? [];
    const part = types.find((kind) => kind.publishable && kind.numbering !== 'none') ?? types.find((kind) => kind.publishable);
    return { noun: part?.noun ?? es.metrics.noun, plural: part?.plural ?? es.board.parts, gender: part?.gender ?? 'feminine' };
  });
  protected readonly emptyDetail = computed(() => fill(this.copy.emptyDetail, { first: firstOf(this.words()) }));
  protected readonly writeFirst = computed(() => fill(this.copy.writeFirst, { first: firstOf(this.words()) }));

  protected write(): void {
    const first = this.report()?.board.unwritten[0];
    if (first) this.openPart.emit({ id: first.id, block: null, sentence: '' });
  }
}
