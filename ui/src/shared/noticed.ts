import { type Signal, effect, signal } from '@angular/core';
import { WAIT } from '../rules/waits';

/** Whether what `source` tells has lasted long enough to be shown: below it, nothing is seen. Call it where dependencies are injected. */
export function noticed(source: () => boolean, after: number = WAIT.quiet): Signal<boolean> {
  const shown = signal(false);
  effect((onCleanup) => {
    if (!source()) {
      shown.set(false);
      return;
    }
    const timer = setTimeout(() => shown.set(true), after);
    onCleanup(() => clearTimeout(timer));
  });
  return shown.asReadonly();
}
