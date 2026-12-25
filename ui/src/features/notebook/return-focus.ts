import { ElementRef, Injector, type Signal, afterNextRender, effect, inject } from '@angular/core';

/** When the form of an entry closes, the keyboard goes back to the row it was opened from. */
export function returnFocus(editing: Signal<string | null>): void {
  const host = inject<ElementRef<HTMLElement>>(ElementRef);
  const injector = inject(Injector);
  let edited: string | null = null;
  effect(() => {
    const now = editing();
    const closed = now === null ? edited : null;
    edited = now;
    if (closed === null) return;
    afterNextRender(() => host.nativeElement.querySelector<HTMLElement>(`.head[data-entry="${CSS.escape(closed)}"]`)?.focus(), { injector });
  });
}
