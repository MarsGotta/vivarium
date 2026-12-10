import { ChangeDetectionStrategy, Component, ElementRef, afterRenderEffect, computed, inject, viewChild } from '@angular/core';
import { KiButton, KiButtonGroup, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { CommentsStore } from '../../state/comments.store';
import { ReviewNotice } from './review-notice';
import { ReviewStore } from '../../state/review.store';
import { CommentCard } from './comment-card';

@Component({
  selector: 'vv-comment-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiButtonGroup, KiIcon, CommentCard, ReviewNotice],
  templateUrl: './comment-panel.html',
  styleUrl: './comment-panel.css',
})
export class CommentPanel {
  protected readonly store = inject(CommentsStore);
  protected readonly review = inject(ReviewStore);
  protected readonly toggle = (open: boolean): boolean => !open;
  protected readonly copy = es.comments;
  private readonly note = viewChild<ElementRef<HTMLTextAreaElement>>('note');

  protected readonly openLine = computed(() => {
    if (!this.store.cards()?.length && !this.store.draft()) return this.copy.empty;
    const count = this.store.openCount();
    return count === 1 ? this.copy.openOne : this.copy.openMany.replace('{count}', String(count));
  });

  protected readonly detachedLine = computed(() => {
    const count = this.store.detached().length;
    return count === 1 ? this.copy.detachedOne : this.copy.detachedMany.replace('{count}', String(count));
  });

  protected readonly hasResolved = computed(() => this.store.cards()?.some(({ comment }) => comment.status !== 'open'));

  constructor() {
    afterRenderEffect(() => this.note()?.nativeElement.focus());
  }
}
