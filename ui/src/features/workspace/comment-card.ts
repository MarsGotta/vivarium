import { ChangeDetectionStrategy, Component, ElementRef, afterRenderEffect, computed, inject, input } from '@angular/core';
import { KiBadge, KiButton, KiButtonGroup } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CommentCard as Card } from '../../engine/bindings';
import { CommentsStore, commentLabel } from '../../state/comments.store';
import { CommentActions } from './comment-actions';
import { CommentMenu } from './comment-menu';

@Component({
  selector: 'vv-comment-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, KiButtonGroup, CommentActions, CommentMenu],
  templateUrl: './comment-card.html',
  styleUrl: './comment-panel.css',
  host: {
    '[class.review-card]': 'true',
    '[class.review-active]': 'active() && !threaded()',
    '[class.review-state]': 'resolved() || confirming() || threaded()',
  },
})
export class CommentCard {
  readonly card = input.required<Card>();
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly store = inject(CommentsStore);
  protected readonly copy = es.comments;
  protected readonly item = computed(() => this.card().comment);
  protected readonly label = computed(() => commentLabel(this.item()));
  protected readonly threaded = computed(() => this.item().thread.length > 0);
  protected readonly resolved = computed(() => this.item().status !== 'open');
  protected readonly confirming = computed(() => this.store.confirming()?.id === this.item().id);
  protected readonly menuShown = computed(() => !this.confirming() && !this.resolved());
  protected readonly active = computed(() => this.store.active() === this.item().id && !this.resolved() && !this.confirming());
  protected readonly byline = computed(() => {
    if (this.confirming()) return this.copy.rejectTitle;
    const { status, author } = this.item();
    if (status === 'accepted') return this.copy.accepted;
    if (status === 'rejected') return this.copy.rejected;
    if (this.item().proposalUpdated) return this.copy.updated;
    return author === 'author' ? this.copy.own : '';
  });
  protected readonly rationale = computed(() => this.item().author === 'vivarium'
    ? fill(es.roots.formerRationale, { name: this.item().quote }) : this.item().rationale);
  protected readonly failure = computed(() => {
    const error = this.store.failure();
    return error?.id === this.item().id ? this.copy[error.kind] : '';
  });

  constructor() {
    afterRenderEffect(() => {
      if (this.active()) this.element.nativeElement.scrollIntoView({ block: 'nearest' });
    });
  }
}
