import { Injectable, inject, signal } from '@angular/core';
import type { BookChoice, BookReceipt } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';

/** Which work «Publicar la obra…» was asked for, from the card of the library or from the open tree. */
@Injectable({ providedIn: 'root' })
export class BookRequest {
  readonly workId = signal<string | null>(null);
}

/** What «Publicar la obra…» writes: the files of the book and the record that it was published. */
@Injectable({ providedIn: 'root' })
export class BookStore {
  private readonly engine = inject(Engine);

  /** The system's own question for the folder of the outputs. Null when she closes it. */
  chooseFolder(workId: string): Promise<string | null> {
    return this.engine.chooseOutputsFolder(workId);
  }

  save(workId: string, choice: BookChoice): Promise<BookReceipt> {
    return this.engine.saveBook(workId, choice);
  }

  /** Stops the saving under way, which then writes nothing. */
  cancel(): Promise<void> {
    return this.engine.cancelBook();
  }

  /** Records that the author published the work today. */
  markPublished(workId: string): Promise<void> {
    return this.engine.markBookPublished(workId);
  }
}
