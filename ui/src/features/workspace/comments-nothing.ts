import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiEmptyState, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { CommentsStore } from '../../state/comments.store';

/** What the comments panel says when there is nothing in it yet: what puts a comment there. */
@Component({
  selector: 'vv-comments-nothing',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiEmptyState, KiIcon],
  templateUrl: './comments-nothing.html',
  styleUrl: './comments-nothing.css',
})
export class CommentsNothing {
  private readonly store = inject(CommentsStore);
  protected readonly copy = es.comments;
  /** No comment of any kind yet, apart from any filter. */
  protected readonly nothing = computed(
    () => !this.store.visible().length && !this.store.detached().length && !this.store.resolved() && !this.store.hasResolved() && !this.store.labels().length,
  );
}
