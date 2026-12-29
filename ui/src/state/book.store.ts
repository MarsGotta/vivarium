import { Injectable, signal } from '@angular/core';

/** Which work «Publicar la obra…» was asked for, from the card of the library or from the open tree. */
@Injectable({ providedIn: 'root' })
export class BookRequest {
  readonly workId = signal<string | null>(null);
}
