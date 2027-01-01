import { Injectable, computed, signal } from '@angular/core';
import { type Place, remember, samePlace, walkBack } from '../../rules/shell/history';

/**
 * The places the author has been in the open work, newest last: «Atrás» takes the last one that is not where they are, and
 * «Adelante» takes back the one «Atrás» left, until the author goes somewhere new.
 */
@Injectable()
export class ScreenHistory {
  private readonly places = signal<readonly Place[]>([]);
  private readonly ahead = signal<readonly Place[]>([]);
  /** Whether «Atrás» left a place that «Adelante» can come back to. */
  readonly canForward = computed(() => this.ahead().length > 0);

  note(place: Place): void {
    this.places.update((stack) => remember(stack, place));
  }

  /** The author went somewhere new: what «Atrás» left is no longer ahead. */
  clearAhead(): void {
    if (this.ahead().length > 0) this.ahead.set([]);
  }

  /**
   * Takes the place to go back to, or null when there is none; `current` is what «Adelante» will bring back. `again` when the
   * place taken just before was gone: she is still leaving `current`, which is kept already.
   */
  take(current: Place | null, again = false): Place | null {
    const { target, rest } = walkBack(this.places(), current);
    this.places.set(rest);
    if (target && current && !again) this.ahead.update((stack) => [...stack, current]);
    return target;
  }

  /** Takes the place «Atrás» left, or null; `current` goes back on the places to return to, once however many are gone. */
  takeAhead(current: Place | null, again = false): Place | null {
    let rest = this.ahead();
    while (rest.length > 0) {
      const target = rest.at(-1) ?? null;
      rest = rest.slice(0, -1);
      if (target && !samePlace(target, current)) {
        this.ahead.set(rest);
        if (current && !again) this.places.update((stack) => remember(stack, current));
        return target;
      }
    }
    this.ahead.set(rest);
    return null;
  }
}
