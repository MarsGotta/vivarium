import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { es, fill } from '../../../copy/es';
import type { IndexedCraft } from '../../../engine/bindings';
import { repeated } from '../../../rules/story/metrics';
import { longLine, rhythmLine } from '../../../rules/language/norm';
import { MetricsStore } from '../../../state/story/metrics.store';
import { OpenWorkStore } from '../../../state/tree/open-work.store';

const MAX_BARS = 24;

/** The craft of the part (Revisar): the rhythm of its sentences, how much is dialogue (in a work that has none, how many sentences are long) and what repeats most, with the way to Métricas. */
@Component({
  selector: 'vv-craft-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './craft-card.html',
  styleUrl: './craft-card.css',
})
export class CraftCard {
  readonly craft = input.required<IndexedCraft | null>();
  protected readonly copy = es.norm;
  private readonly metrics = inject(MetricsStore);
  private readonly openWork = inject(OpenWorkStore);

  /** The sentence lengths as at most one bar each, in percent of the longest; a long part is sampled evenly. */
  protected readonly bars = computed(() => {
    const lengths = this.craft()?.rhythm.flat() ?? [];
    const wanted = Math.min(lengths.length, MAX_BARS);
    const sampled = Array.from({ length: wanted }, (_, i) => lengths[Math.floor(i * lengths.length / wanted)] ?? 0);
    const longest = Math.max(1, ...sampled);
    return sampled.map((length) => Math.max(8, Math.round(length * 100 / longest)));
  });
  /** «Ritmo variado · diálogo 38 % · lo que más repites: «mirar» ×6, «todavía» ×4»: her watched words first, then the most repeated. */
  protected readonly line = computed(() => {
    const craft = this.craft();
    const words = repeated(craft?.crutch ?? [], craft?.repeats ?? []).map(({ word, count }) => fill(es.metrics.repetition, { word, count: String(count) }));
    return [
      rhythmLine(craft?.rhythm.flat() ?? []),
      this.speech(craft),
      ...(words.length ? [fill(this.copy.repeatsLine, { words: words.join(', ') })] : []),
    ].filter(Boolean).join(es.titleBar.crumbSeparator);
  });

  /** How much of it is dialogue; in a work that writes none, the sentences that are hard to follow. */
  private speech(craft: IndexedCraft | null): string {
    return this.openWork.talks() ? fill(this.copy.dialogueLine, { n: String(craft?.dialogue ?? 0) }) : longLine(craft?.rhythm.flat() ?? []);
  }

  protected openCraft(event: Event): void {
    event.preventDefault();
    this.metrics.look('craft');
  }
}
