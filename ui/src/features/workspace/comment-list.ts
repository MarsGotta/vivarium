import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiDivider } from '@kimen/angular';
import { bySecondReading } from '../../rules/second-reading';
import { Skeleton } from '../../shared/skeleton';
import { CommentsStore } from '../../state/comments.store';
import { SecondReadingStore } from '../../state/second-reading.store';
import { CommentCard } from './comment-card';
import { CommentsNothing } from './comments-nothing';

/**
 * The comments of the open part. What a second reading left goes first, under its own heading (P23), and stays there once the
 * part is approved; while it reads, the place of what is about to come is kept.
 */
@Component({
  selector: 'vv-comment-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiDivider, CommentCard, CommentsNothing, Skeleton],
  template: `
    @if (second.active()) {
      <div class="coming" aria-busy="true" aria-hidden="true"><vv-skeleton shape="comment" /></div>
    }
    @for (group of list().groups; track group.model) {
      <p class="vv-meta second-reading">{{ group.heading }}</p>
      @for (card of group.cards; track card.comment.id) {
        <vv-comment-card [card]="card" />
      }
    }
    @if (list().groups.length && list().rest.length) {
      <ki-divider />
    }
    @for (card of list().rest; track card.comment.id) {
      <vv-comment-card [card]="card" />
    }
    @if (!second.active()) {
      <vv-comments-nothing />
    }
  `,
  styles: `
    :host {
      display: contents;
    }

    .coming {
      flex-shrink: 0;
      padding: 12px 14px;
      border: 1px solid var(--vv-line);
      border-radius: 12px;
      background: var(--vv-raised);
    }

    .second-reading {
      margin: 0 2px;
    }

    ki-divider {
      flex-shrink: 0;
      margin-block: 4px;
    }
  `,
})
export class CommentList {
  private readonly store = inject(CommentsStore);
  protected readonly second = inject(SecondReadingStore);
  protected readonly list = computed(() => bySecondReading(this.store.visible(), Date.now() / 1000));
}
