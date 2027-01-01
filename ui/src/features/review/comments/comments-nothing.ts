import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import { CommentsStore } from '../../../state/review/comments.store';

/**
 * What the comments panel says when there is nothing in it yet, in the panel's own pattern («Escribes sin IA»): a tile with
 * its icon, a title and what puts a comment there, left-aligned and said once.
 */
@Component({
  selector: 'vv-comments-nothing',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './comments-nothing.html',
  styleUrl: './comments-nothing.css',
})
export class CommentsNothing {
  private readonly store = inject(CommentsStore);
  protected readonly copy = es.comments;
  protected readonly nothing = this.store.nothing;
}
