import { Injectable, inject, signal } from '@angular/core';
import type { EditAction } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';

/** What the rest of the window needs to know of the menu of the text: whether it is open, and how to ask for it. */
@Injectable({ providedIn: 'root' })
export class TextMenuStore {
  private readonly engine = inject(Engine);
  /** Whether the menu, or the card of «Consultar», is on screen: the bar of the selection and the previews stay out of its way. */
  readonly open = signal(false);
  /** A name in the text that may be several roots was clicked: the menu opens on it, to choose one. */
  readonly asked = signal<HTMLElement | null>(null);

  /** Cut, copy, paste and the rest, as the Mac does them in the field that has the keyboard. */
  edit(action: EditAction): Promise<void> {
    return this.engine.editText(action);
  }
}
