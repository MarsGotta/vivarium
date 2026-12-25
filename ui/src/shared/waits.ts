import { Directive, ElementRef, booleanAttribute, effect, inject, input, signal } from '@angular/core';
import { es } from '../copy/es';
import { WAIT } from '../rules/waits';

type Waiting = HTMLElement & { loading: boolean; disabled: boolean };
/** How long after the press the work it asked for may start and still be the button's own. */
const OWN_PRESS = 1_000;
/** The last button she pressed: the work that starts now is that one's, not that of a neighbour she pressed just before. */
let last: HTMLElement | null = null;

/**
 * A button that waits for what it started (EstadosCarga): it cannot be pressed twice, and once the wait is noticed it turns
 * without changing its width, while the other buttons that wait for the same work are simply unavailable. Below 200 ms
 * nothing is seen.
 */
@Directive({ selector: 'ki-button[waits], ki-icon-button[waits]' })
export class Waits {
  /** The work this button and its neighbours wait for is under way. */
  readonly waits = input.required<boolean>();
  /** Why else it is unavailable: the same binding the button takes. */
  readonly disabled = input(false, { transform: booleanAttribute });
  private readonly button = inject<ElementRef<Waiting>>(ElementRef).nativeElement;
  private readonly noticed = signal(false);
  private pressedAt = -OWN_PRESS;
  private own = false;

  constructor() {
    this.button.setAttribute('loading-label', es.waits.working);
    this.button.addEventListener('click', (event) => this.press(event), { capture: true });
    effect((onCleanup) => {
      if (!this.waits()) {
        this.noticed.set(false);
        return;
      }
      this.own = last === this.button && performance.now() - this.pressedAt < OWN_PRESS;
      const timer = setTimeout(() => this.noticed.set(true), WAIT.quiet);
      onCleanup(() => clearTimeout(timer));
    });
    effect(() => {
      const noticed = this.noticed();
      this.button.loading = noticed && this.own;
      this.button.disabled = this.disabled() || (noticed && !this.own);
    });
  }

  private press(event: Event): void {
    if (this.waits()) {
      event.stopImmediatePropagation();
      return;
    }
    last = this.button;
    this.pressedAt = performance.now();
  }
}
