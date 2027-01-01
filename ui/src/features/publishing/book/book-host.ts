import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { BookRequest } from '../../../state/publishing/book.store';
import { BookDialog } from './book-dialog';

/** «Publicar la obra…» over whatever screen asked for it. */
@Component({
  selector: 'vv-book-host',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [BookDialog],
  template: `@if (request.workId(); as id) { <vv-book-dialog [workId]="id" (closed)="request.workId.set(null)" /> }`,
})
export class BookHost {
  protected readonly request = inject(BookRequest);
}
