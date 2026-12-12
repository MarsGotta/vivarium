import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { IndexedCraft } from '../../engine/bindings';
import { repeated } from '../../rules/metrics';
import { MetricsStore } from '../../state/metrics.store';
import { StyleFindings } from './style-findings';

const MAX_BARS = 14;

/** "Oficio de esta parte" as Comprobar.dc.html draws it: rhythm, dialogue and what repeats, from the checked text. */
@Component({
  selector: 'vv-craft-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [StyleFindings],
  templateUrl: './craft-card.html',
  styleUrl: './craft-card.css',
})
export class CraftCard {
  readonly craft = input.required<IndexedCraft | null>();
  protected readonly copy = es.norm;
  private readonly metrics = inject(MetricsStore);

  /** The sentence lengths as at most one bar each; a long part is sampled evenly. */
  protected readonly bars = computed(() => {
    const lengths = this.craft()?.rhythm.flat() ?? [];
    const wanted = Math.min(lengths.length, MAX_BARS);
    return Array.from({ length: wanted }, (_, i) => Math.max(2, Math.min(20, lengths[Math.floor(i * lengths.length / wanted)])));
  });
  protected readonly barsLabel = computed(() => (this.craft()?.rhythm.flat() ?? []).join(', '));
  protected readonly repeats = computed(() => repeated(this.craft()?.crutch ?? [], this.craft()?.repeats ?? []).map(({ word, count }) => fill(es.metrics.repetition, { word, count: String(count) })));

  protected openCraft(event: Event): void {
    event.preventDefault();
    this.metrics.view.set('craft');
  }
}
