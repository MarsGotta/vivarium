import { Injectable, computed, inject } from '@angular/core';
import { OpenWorkStore } from '../tree/open-work.store';

/**
 * What each view had chosen when the author left it for what «Abrir» opened, so that going back finds it as it was (ComoSeUsa).
 * Opening the view from the lateral or the bar starts it anew, and so does another visit of the work.
 */
@Injectable({ providedIn: 'root' })
export class ViewMemory {
  private readonly open = inject(OpenWorkStore);
  private readonly kept = computed(() => {
    this.open.visits();
    return new Map<string, unknown>();
  });

  keep(view: string, state: unknown): void {
    this.kept().set(view, state);
  }

  recall<T>(view: string): T | null {
    return (this.kept().get(view) as T | undefined) ?? null;
  }

  forget(view: string): void {
    this.kept().delete(view);
  }
}
