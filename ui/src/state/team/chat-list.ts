import { DestroyRef, Injectable, computed, inject, signal } from '@angular/core';
import { LayoutStore } from '../shell/layout.store';

/** Below this the list starts folded and opens over the conversation (ChatVentanaEstados, «Ventana estrecha»). */
const NARROW = '(max-width: 899px)';

/** Whether the list of conversations is beside the chat of the whole window: as she left it, or over it for a moment in a narrow one. */
@Injectable({ providedIn: 'root' })
export class ChatList {
  private readonly layout = inject(LayoutStore);
  private readonly query = window.matchMedia(NARROW);
  readonly narrow = signal(this.query.matches);
  private readonly over = signal(false);
  readonly shown = computed(() => (this.narrow() ? this.over() : this.layout.conversations()));

  constructor() {
    const heard = (event: MediaQueryListEvent): void => {
      this.over.set(false);
      this.narrow.set(event.matches);
    };
    this.query.addEventListener('change', heard);
    inject(DestroyRef).onDestroy(() => this.query.removeEventListener('change', heard));
  }

  toggle(): void {
    if (this.narrow()) this.over.set(!this.over());
    else this.layout.showConversations(!this.layout.conversations());
  }

  /** The list that stood over the conversation goes; one that is beside it stays. */
  leave(): boolean {
    const over = this.narrow() && this.over();
    this.over.set(false);
    return over;
  }
}
