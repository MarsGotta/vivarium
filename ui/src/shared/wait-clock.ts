import { DestroyRef, type Signal, computed, inject, signal } from '@angular/core';
import { nextWaitTick, waitStage, type WaitStage } from '../rules/waits';

/** The clock of one wait: how long it has lasted, how long nothing has come, and what of that is to be shown. */
export interface WaitClock {
  readonly elapsed: Signal<number>;
  readonly stage: Signal<WaitStage>;
  /** Milliseconds since the last sign of life. */
  readonly silence: Signal<number>;
  /** Something came, or the author chose to go on waiting: the wait is not stuck. */
  beat(): void;
  restart(): void;
}

/** Call it where dependencies are injected: the clock stops with its component. */
export function waitClock(): WaitClock {
  const elapsed = signal(0);
  const heard = signal(0);
  let began = performance.now();
  let timer = 0;
  const tick = (): void => {
    timer = window.setTimeout(() => {
      elapsed.set(performance.now() - began);
      tick();
    }, nextWaitTick(performance.now() - began));
  };
  tick();
  inject(DestroyRef).onDestroy(() => clearTimeout(timer));
  return {
    elapsed: elapsed.asReadonly(),
    stage: computed(() => waitStage(elapsed(), heard())),
    silence: computed(() => elapsed() - heard()),
    beat: () => heard.set(performance.now() - began),
    restart: () => {
      began = performance.now();
      elapsed.set(0);
      heard.set(0);
    },
  };
}
