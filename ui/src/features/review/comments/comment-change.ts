import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import type { Comment } from '../../../engine/bindings';
import { aroundCut } from '../../../rules/review/review';

/** The words of a comment as they go inside its paragraph: what it quotes, or what it proposes in their place. */
@Component({
  selector: 'vv-comment-change',
  changeDetection: ChangeDetectionStrategy.OnPush,
  // Written without blanks between its pieces: the paragraph keeps them as they are.
  template: `@if (comment().proposal !== null) {<span>{{ around().before }}</span><span class="vv-del">{{ comment().quote }}</span>@if (comment().proposal) {&ngsp;<span class="vv-add">{{ comment().proposal }}</span>}<span>{{ around().after }}</span>} @else {«{{ comment().quote }}»}`,
})
export class CommentChange {
  readonly comment = input.required<Comment>();
  /** A proposal that only cuts is shown inside its sentence; any other says by itself what it changes. */
  protected readonly around = computed(() => (this.comment().proposal === '' ? aroundCut(this.comment()) : { before: '', after: '' }));
}
