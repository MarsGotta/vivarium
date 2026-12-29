import { Injectable, signal } from '@angular/core';

/** Which work «Ajustes del árbol…» was asked for from its card: it opens first, and then its settings. */
@Injectable({ providedIn: 'root' })
export class TreeSettingsRequest {
  readonly workId = signal<string | null>(null);
}
