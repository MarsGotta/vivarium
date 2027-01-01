import { Injectable, signal } from '@angular/core';
import type { Preparation } from '../../engine/bindings';

/** What the open part's Preparar tab shows: the editor pane reads it from the engine and the panel renders it. */
@Injectable({ providedIn: 'root' })
export class PreparationStore {
  readonly context = signal<Preparation | null>(null);
  /** The part «Preparar la parte» of «Dónde estamos» opened: its card shows unfolded once, when the part comes on screen. */
  readonly unfoldFor = signal<string | null>(null);
}
