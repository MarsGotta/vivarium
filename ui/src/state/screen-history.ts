import { Injectable, computed, signal } from '@angular/core';
import { type Place, remember, walkBack } from '../rules/history';

/** The places the author has been in the open work, newest last: «Atrás» takes the last one that is not where they are. */
@Injectable()
export class ScreenHistory {
  private readonly places = signal<readonly Place[]>([]);
  readonly any = computed(() => this.places().length > 0);

  note(place: Place): void {
    this.places.update((stack) => remember(stack, place));
  }

  /** Takes the place to go back to, or null when there is none. */
  take(current: Place | null): Place | null {
    const { target, rest } = walkBack(this.places(), current);
    this.places.set(rest);
    return target;
  }
}
