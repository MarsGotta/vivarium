import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import { es } from '../../../copy/es';
import type { Comment } from '../../../engine/bindings';
import { speaker } from '../../../rules/review/review';

@Component({
  selector: 'article[vv-detached-comment]',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './detached-comment.html',
  styleUrl: './comment-panel.css',
  host: { class: 'review-card review-loose review-state' },
})
export class DetachedComment {
  readonly comment = input.required<Comment>();
  protected readonly copy = es.comments;
  protected readonly speaker = speaker;
}
