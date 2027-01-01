import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton, KiCard } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { startedWords } from '../../rules/bring-in/bring-in';
import { Waits } from '../../shared/waits';

/** "La migración se detuvo": a conversion that was cut off, to resume where it stopped or to go back. */
@Component({
  selector: 'vv-stopped-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiCard, Waits],
  templateUrl: './stopped-card.html',
  styleUrl: './stopped-card.css',
})
export class StoppedCard {
  readonly done = input.required<number>();
  readonly total = input.required<number>();
  readonly at = input<string | null>(null);
  readonly busy = input(false);
  readonly resumed = output<void>();
  readonly undone = output<void>();
  protected readonly copy = es.bringIn;
  protected readonly body = computed(() => fill(this.copy.stoppedBody, { done: String(this.done()), total: String(this.total()) }));
  protected readonly when = computed(() => startedWords(this.at(), Math.floor(Date.now() / 1000)));
}
