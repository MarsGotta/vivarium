import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiDivider } from '@kimen/angular';
import { es } from '../../../copy/es';
import { noneLeftOpen } from '../../../rules/review/review';
import { bySecondReading } from '../../../rules/review/second-reading';
import { Skeleton } from '../../../shared/skeleton';
import { CommentsStore } from '../../../state/review/comments.store';
import { SecondReadingStore } from '../../../state/review/second-reading.store';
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
      <div class="coming" [class.alone]="store.nothing()" aria-busy="true" aria-hidden="true"><vv-skeleton shape="comment" /></div>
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
    @if (noneOpen()) {
      <p class="none-open" role="status">{{ copy.noneOpen }}</p>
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

    /* With no head over it, it starts 16 under the line of the tabs: these and the 4 of the list (SegundaLectura.dc.html). */
    .coming.alone {
      margin-top: 12px;
    }

    .second-reading {
      margin: 0 2px;
    }

    /* A list with nothing left to show says it (SegundaLectura.dc.html). */
    .none-open {
      margin: var(--vv-s2) 2px;
      font-size: var(--vv-text-ui);
      line-height: var(--vv-s5);
      color: var(--vv-ink-2);
    }

    ki-divider {
      flex-shrink: 0;
      margin-block: 4px;
    }
  `,
})
export class CommentList {
  protected readonly store = inject(CommentsStore);
  protected readonly second = inject(SecondReadingStore);
  protected readonly list = computed(() => bySecondReading(this.store.visible(), Date.now() / 1000));
  protected readonly copy = es.comments;
  protected readonly noneOpen = computed(() => !this.second.active() && !this.store.resolved() && noneLeftOpen(this.store.cards() ?? []));
}
