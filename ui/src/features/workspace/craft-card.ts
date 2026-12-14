import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { IndexedCraft } from '../../engine/bindings';
import { repeated } from '../../rules/metrics';
import { MetricsStore } from '../../state/metrics.store';
import { StyleFindings } from './style-findings';

const MAX_BARS = 24;

/** «Oficio de esta parte» as PropComprobar draws it: the rhythm of the sentences, the dialogue and what repeats, from the checked text. */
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

  /** The sentence lengths as at most one bar each, in percent of the longest; a long part is sampled evenly. */
  protected readonly bars = computed(() => {
    const lengths = this.craft()?.rhythm.flat() ?? [];
    const wanted = Math.min(lengths.length, MAX_BARS);
    const sampled = Array.from({ length: wanted }, (_, i) => lengths[Math.floor(i * lengths.length / wanted)] ?? 0);
    const longest = Math.max(1, ...sampled);
    return sampled.map((length) => Math.max(8, Math.round(length * 100 / longest)));
  });
  protected readonly barsLabel = computed(() => (this.craft()?.rhythm.flat() ?? []).join(', '));
  /** «Diálogo 38 % · lo que más repites: «mirar» ×6, «todavía» ×4»: the author's watched words first, then the most repeated. */
  protected readonly line = computed(() => {
    const craft = this.craft();
    const words = repeated(craft?.crutch ?? [], craft?.repeats ?? []).map(({ word, count }) => fill(es.metrics.repetition, { word, count: String(count) }));
    const dialogue = fill(this.copy.dialogueLine, { n: String(craft?.dialogue ?? 0) });
    return words.length ? `${dialogue}${es.titleBar.crumbSeparator}${fill(this.copy.repeatsLine, { words: words.join(', ') })}` : dialogue;
  });

  protected openCraft(event: Event): void {
    event.preventDefault();
    this.metrics.view.set('craft');
  }
}
