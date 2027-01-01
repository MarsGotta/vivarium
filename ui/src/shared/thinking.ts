import { ChangeDetectionStrategy, Component, booleanAttribute, computed, effect, inject, input, output, untracked } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../copy/es';
import { waitedFor } from '../rules/waits';
import { AgentSigns } from '../engine/agent-signs';
import { Copa } from './copa';
import { waitClock } from './wait-clock';

/**
 * The AI at work (EstadosCarga, «Piensa la IA»): the mark breathes, a line says what it is reading, the gap has the shape of an
 * answer, and it can always be stopped. Past ten seconds it says for how long; after thirty with no sign of life it says so
 * and lets the author choose.
 */
@Component({
  selector: 'vv-thinking',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Copa, KiButton, KiIcon],
  template: `
    <div class="line">
      <vv-copa [size]="line() ? 18 : 24" state="working" />
      <span class="reading">
        <span class="says" role="status">{{ says() }}</span>
        @if (clock.stage() === 'long' || clock.stage() === 'stuck') {&ngsp;<span class="since" aria-hidden="true">{{ since() }}</span>}
      </span>
      @if (line() && stoppable() && ownStop()) {
        <ki-button class="stop" variant="quaternary" size="xs" (click)="stopped.emit()"><ki-icon slot="start" name="square" />{{ copy.stop }}</ki-button>
      }
    </div>
    @if (clock.stage() === 'stuck') {
      <div class="stuck" role="status">
        <b>{{ copy.stuckTitle }}</b>
        <p>{{ stuck() }}</p>
        <div class="ways">
          <ki-button variant="secondary" size="sm" (click)="clock.beat()">{{ copy.goOn }}</ki-button>
          @if (stoppable()) { <ki-button variant="quaternary" size="sm" (click)="stopped.emit()">{{ copy.stop }}</ki-button> }
        </div>
      </div>
    } @else if (!line()) {
      <div class="bones" aria-hidden="true"><span class="vv-sk"></span><span class="vv-sk short"></span></div>
      @if (stoppable() && ownStop()) {
        <ki-button class="under" variant="quaternary" size="xs" (click)="stopped.emit()"><ki-icon slot="start" name="square" />{{ copy.stop }}</ki-button>
      }
    }
  `,
  styles: `
    :host { display: block; font-size: 13px; line-height: 20px; color: var(--vv-ink-2); }
    .line { display: flex; align-items: center; gap: 10px; }
    :host([data-line]) .line { gap: 8px; }
    .reading { min-width: 0; overflow-wrap: anywhere; }
    .since { white-space: nowrap; color: var(--vv-ink-3); }
    .stop { margin-inline-start: auto; }
    .bones { display: flex; flex-direction: column; gap: 10px; margin: 16px 0 0 34px; }
    .short { width: 82%; }
    .under { margin: 18px 0 0 26px; }
    .stuck { margin: 14px 0 0 34px; }
    :host([data-line]) .stuck { margin: 10px 0 0 26px; }
    .stuck b { font-size: 15px; font-weight: 600; color: var(--vv-ink); }
    .stuck p { margin: 4px 0 14px; }
    .ways { display: flex; gap: 6px; }
  `,
  host: { 'aria-busy': 'true', '[attr.data-line]': "line() ? '' : null" },
})
export class Thinking {
  /** What it is doing: «Leyendo 8 (I) y 8 (II)…». */
  readonly says = input.required<string>();
  /** Who is at work, for the words of a wait with no answer. */
  readonly agent = input<string>();
  /** Whatever changes as its answer comes, besides its signs of life: the clock of the silence starts again. */
  readonly beat = input<unknown>();
  /** Only the line, for the places that keep no room for an answer. */
  readonly line = input(false, { transform: booleanAttribute });
  /** Whether it can be stopped from here. */
  readonly stoppable = input(false, { transform: booleanAttribute });
  /** Whether it draws its own button: a chat's answer is stopped from the composer under it (Chat, EstadosChat). */
  readonly ownStop = input(true, { transform: booleanAttribute });
  readonly stopped = output<void>();
  protected readonly copy = es.waits;
  protected readonly clock = waitClock();
  private readonly signs = inject(AgentSigns);
  protected readonly since = computed(() => fill(this.copy.elapsed, { time: waitedFor(this.clock.elapsed(), this.copy) }));
  protected readonly stuck = computed(() => {
    const time = waitedFor(this.clock.silence(), this.copy);
    const agent = this.agent();
    return agent ? fill(this.copy.stuckAgent, { agent, time }) : fill(this.copy.stuckReading, { time });
  });

  constructor() {
    effect(() => {
      this.beat();
      this.says();
      this.signs.heard();
      untracked(() => this.clock.beat());
    });
  }
}
