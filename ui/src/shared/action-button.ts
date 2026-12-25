import { ChangeDetectionStrategy, Component, DestroyRef, ElementRef, computed, inject, input, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es } from '../copy/es';
import { WAIT } from '../rules/waits';
import { Waits } from './waits';

/** What an action answers: nothing when it went well, or why it could not be done. */
export type ActionOutcome = string | null;

/**
 * A button that says how its action went (EstadosCarga): it turns while it waits, says that it has finished for two seconds
 * without changing its width, and when it fails puts the reason at its side and offers to try again.
 */
@Component({
  selector: 'vv-action-button',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, Waits],
  template: `
    <ki-button #button [variant]="variant()" size="sm" [disabled]="disabled()" [waits]="running() || waiting()" [style.min-width.px]="width()" [attr.data-state]="state()" (click)="press()">
      @if (state() === 'done') { <ki-icon slot="start" name="check" /> } @else if (icon(); as name) { <ki-icon slot="start" [name]="name" /> }{{ words() }}
    </ki-button>
    @if (!told() && reason(); as why) { <span class="why">{{ why }}</span> }
    <span class="said" role="status">{{ state() === 'done' ? done() : told() ? '' : reason() }}</span>
  `,
  styles: `
    :host { display: inline-flex; align-items: center; gap: 10px; min-width: 0; }
    ki-button { flex: none; white-space: nowrap; }
    .why { font-size: 13px; line-height: 20px; color: var(--vv-ink-2); }
    .said { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); }
  `,
})
export class ActionButton {
  readonly run = input.required<() => Promise<ActionOutcome>>();
  readonly label = input.required<string>();
  readonly done = input<string>(es.waits.copied);
  readonly icon = input<string>();
  readonly variant = input<'primary' | 'secondary' | 'quaternary'>('secondary');
  readonly disabled = input(false);
  /** Another action of the same place is under way: this one waits for it. */
  readonly waiting = input(false);
  /** The place says the reason itself, where it has room for it. */
  readonly told = input(false);
  protected readonly running = signal(false);
  protected readonly state = signal<'rest' | 'done' | 'failed'>('rest');
  protected readonly reason = signal<string | null>(null);
  protected readonly width = signal<number | null>(null);
  protected readonly words = computed(() => (this.state() === 'done' ? this.done() : this.state() === 'failed' ? es.waits.retry : this.label()));
  private readonly button = viewChild.required('button', { read: ElementRef<HTMLElement> });
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    inject(DestroyRef).onDestroy(() => clearTimeout(this.timer));
  }

  protected async press(): Promise<void> {
    if (this.running() || this.waiting()) return;
    clearTimeout(this.timer);
    this.width.set(this.button().nativeElement.offsetWidth);
    this.running.set(true);
    const reason = await this.run()().catch(() => es.waits.failed);
    this.running.set(false);
    this.reason.set(reason);
    this.state.set(reason === null ? 'done' : 'failed');
    if (reason === null) this.timer = setTimeout(() => this.rest(), WAIT.done);
    else this.width.set(null);
  }

  private rest(): void {
    this.state.set('rest');
    this.width.set(null);
  }
}
