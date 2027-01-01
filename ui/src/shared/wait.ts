import { ChangeDetectionStrategy, Component, booleanAttribute, computed, input, output, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../copy/es';
import type { SkeletonShape } from '../rules/skeletons';
import { waitedFor } from '../rules/waits';
import { Skeleton } from './skeleton';
import { waitClock } from './wait-clock';

/**
 * A screen, or a piece of one, that waits (EstadosCarga): nothing for a moment, then the shape of what comes; if it is long,
 * what it is doing and for how long; and if nothing answers, a way to go on waiting or to stop. Never a spin without an end.
 */
@Component({
  selector: 'vv-wait',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Skeleton],
  template: `
    <span class="visually-hidden" role="status">{{ said() }}</span>
    @if (over(); as words) {
      <p class="line" role="status">{{ words }} <ki-button variant="secondary" size="sm" (click)="again()">{{ copy.retry }}</ki-button></p>
    } @else if (stage() === 'stuck') {
      <div class="stuck" role="status">
        <b>{{ copy.stuckTitle }}</b>
        <p>{{ stuck() }}</p>
        <div class="ways">
          <ki-button variant="secondary" size="sm" (click)="clock.beat()">{{ copy.goOn }}</ki-button>
          <ki-button variant="quaternary" size="sm" (click)="halt()">{{ copy.stop }}</ki-button>
        </div>
      </div>
    } @else if (stage() !== 'quiet') {
      @if (stage() === 'long') { <p class="line" aria-hidden="true">{{ label() }}{{ since() }}</p> }
      <vv-skeleton [shape]="shape()" />
    }
  `,
  styles: `
    :host { display: block; }
    :host([data-shape='map']) { position: absolute; inset: 0; }
    :host([data-shape='board']) :is(.line, .stuck) { margin: 18px 24px 14px; }
    /* A shape with a column beside it fills the screen, and what is said of a long wait keeps the room of the page. */
    :host(:is([data-shape='calendar'], [data-shape='story'], [data-shape='writing'])) { display: flex; flex-direction: column; min-width: 0; min-height: 0; }
    :host(:is([data-shape='calendar'], [data-shape='story'], [data-shape='writing'])) vv-skeleton { display: flex; flex: 1; min-height: 0; overflow: hidden; }
    :host(:is([data-shape='calendar'], [data-shape='story'], [data-shape='writing'])) :is(.line, .stuck) { margin: 26px 32px 14px; }
    .line { display: flex; align-items: center; gap: 8px; margin: 0 0 20px; font-size: 13px; line-height: 20px; color: var(--vv-ink-2); }
    .stuck { max-width: 420px; font-size: 13px; line-height: 20px; }
    .stuck b { font-size: 15px; font-weight: 600; }
    .stuck p { margin: 4px 0 14px; color: var(--vv-ink-2); }
    .ways { display: flex; gap: 6px; }
    .visually-hidden { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  `,
  host: { 'aria-busy': 'true', '[attr.data-shape]': 'shape()' },
})
export class Wait {
  readonly shape = input<SkeletonShape>('lines');
  /** What is being done, in the words of the place: «Leyendo el documento…». */
  readonly label = input.required<string>();
  /** What holds it has already let the first moment pass, with nothing shown: the shape comes at once. */
  readonly noticed = input(false, { transform: booleanAttribute });
  /** Why it could not be done, once it is known: it takes the place of the gap, with the way to try again. */
  readonly failed = input<string | null>(null);
  /** The author asks for it again, after stopping it or after it failed. */
  readonly retry = output<void>();
  /** The author does not want to wait any longer. */
  readonly halted = output<void>();
  protected readonly copy = es.waits;
  protected readonly clock = waitClock();
  protected readonly stage = computed(() => {
    const stage = this.clock.stage();
    return stage === 'quiet' && this.noticed() ? 'shape' : stage;
  });
  protected readonly stopped = signal(false);
  protected readonly over = computed(() => this.failed() ?? (this.stopped() ? this.copy.stopped : null));
  protected readonly said = computed(() => (this.stage() === 'quiet' || this.over() ? '' : this.label()));
  protected readonly since = computed(() => fill(this.copy.elapsed, { time: waitedFor(this.clock.elapsed(), this.copy) }));
  protected readonly stuck = computed(() => fill(this.copy.stuckReading, { time: waitedFor(this.clock.silence(), this.copy) }));

  protected halt(): void {
    this.stopped.set(true);
    this.halted.emit();
  }

  protected again(): void {
    this.clock.restart();
    this.stopped.set(false);
    this.retry.emit();
  }
}
