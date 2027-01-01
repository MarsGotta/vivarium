import { Injectable, signal } from '@angular/core';

/**
 * Which types of roots the author folded or opened in the lateral, per work, for as long as the app is open: once she
 * changes one, the lateral keeps her choice when it comes back to Raíces (S37). Until then it opens as PropLateral draws.
 */
@Injectable({ providedIn: 'root' })
export class RootFolds {
  /** The open types of each work whose author changed any, by the work's id. */
  private readonly chosen = signal<ReadonlyMap<string, ReadonlySet<string>>>(new Map());

  /** The open types of the work: the author's choice, or `defaults` while she has made none. */
  open(work: string, defaults: ReadonlySet<string>): ReadonlySet<string> {
    return this.chosen().get(work) ?? defaults;
  }

  /** Opens or folds one type, starting from what is open now. */
  set(work: string, type: string, open: boolean, now: ReadonlySet<string>): void {
    const next = new Set(now);
    if (open) next.add(type);
    else next.delete(type);
    this.chosen.set(new Map([...this.chosen(), [work, next]]));
  }
}
