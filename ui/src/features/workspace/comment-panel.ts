import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiButtonGroup, KiIcon, KiMenu, KiMenuGroup, KiMenuItem } from '@kimen/angular';
import type { CommentLabel } from '../../engine/bindings';
import { es } from '../../copy/es';
import { CommentsStore } from '../../state/comments.store';
import { ReviewNotice } from './review-notice';
import { ReviewStore } from '../../state/review.store';
import { SecondReadingStore } from '../../state/second-reading.store';
import { CommentCard } from './comment-card';
import { CommentsNothing } from './comments-nothing';
import { DetachedComment } from './detached-comment';

@Component({
  selector: 'vv-comment-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiButtonGroup, KiIcon, KiMenu, KiMenuGroup, KiMenuItem, CommentCard, CommentsNothing, DetachedComment, ReviewNotice],
  templateUrl: './comment-panel.html',
  styleUrl: './comment-panel.css',
  host: { class: 'review-panel' },
})
export class CommentPanel {
  protected readonly store = inject(CommentsStore);
  protected readonly review = inject(ReviewStore);
  protected readonly reading = inject(SecondReadingStore);
  protected pickLabel(event: Event): void {
    this.store.toggleLabel((event as CustomEvent<{ value: string }>).detail.value as CommentLabel);
  }

  protected readonly toggle = (open: boolean): boolean => !open;
  protected readonly copy = es.comments;

  protected readonly openLine = computed(() => {
    if (!this.store.cards()?.length) return this.copy.empty;
    const count = this.store.openCount();
    return count === 1 ? this.copy.openOne : this.copy.openMany.replace('{count}', String(count));
  });

  protected readonly detachedLine = computed(() => {
    const count = this.store.detached().length;
    return count === 1 ? this.copy.detachedOne : this.copy.detachedMany.replace('{count}', String(count));
  });
}
