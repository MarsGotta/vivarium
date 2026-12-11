import { ChangeDetectionStrategy, Component, ElementRef, afterRenderEffect, computed, inject, viewChild } from '@angular/core';
import { KiBadge, KiButton, KiButtonGroup, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { ChatStore } from '../../state/chat.store';
import { CommentsStore } from '../../state/comments.store';
import { ReviewNotice } from './review-notice';
import { ReviewStore } from '../../state/review.store';
import { CommentCard } from './comment-card';
import { DetachedComment } from './detached-comment';

@Component({
  selector: 'vv-comment-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, KiButtonGroup, KiIcon, CommentCard, DetachedComment, ReviewNotice],
  templateUrl: './comment-panel.html',
  styleUrl: './comment-panel.css',
  host: { class: 'review-panel' },
})
export class CommentPanel {
  protected readonly store = inject(CommentsStore);
  protected readonly review = inject(ReviewStore);
  protected readonly chat = inject(ChatStore);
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

  protected async sendNote(text: string): Promise<void> {
    if (!this.review.canDiscuss() || this.review.busy() || this.chat.running()) return;
    const comment = await this.store.keep(text);
    if (comment) await this.review.discuss(comment, null);
  }

  constructor() {
    afterRenderEffect(() => this.note()?.nativeElement.focus());
  }
}
