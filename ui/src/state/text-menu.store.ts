import { Injectable, signal } from '@angular/core';

/** What the rest of the window needs to know of the menu of the text: whether it is open, and how to ask for it. */
@Injectable({ providedIn: 'root' })
export class TextMenuStore {
  /** Whether the menu, or the card of «Consultar», is on screen: the bar of the selection and the previews stay out of its way. */
  readonly open = signal(false);
  /** A name in the text that may be several roots was clicked: the menu opens on it, to choose one. */
  readonly asked = signal<HTMLElement | null>(null);
}
