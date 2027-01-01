import { ChangeDetectionStrategy, Component, ElementRef, afterRenderEffect, computed, inject, input } from '@angular/core';
import { KiBadge, KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { CommentCard as Card } from '../../../engine/bindings';
import { finerLabel, speaker } from '../../../rules/review/review';
import { CommentsStore } from '../../../state/review/comments.store';
import { SceneStore } from '../../../state/writing/scenes.store';
import { CommentActions } from './comment-actions';
import { CommentChange } from './comment-change';
import { CommentMenu } from './comment-menu';
import { MarkdownLine } from '../../../shared/markdown-line';

@Component({
  selector: 'vv-comment-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, CommentActions, CommentChange, CommentMenu, MarkdownLine],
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
  private readonly scenes = inject(SceneStore);
  /** The scene the comment's passage is in, said only when the part has more than one. */
  protected readonly scene = computed(() => {
    const block = this.card().ranges[0]?.blockId;
    if (!block || this.scenes.open().length < 2) return null;
    const found = this.scenes.sceneOf(block);
    return found ? fill(es.scenes.scene, { n: String(found.index + 1) }) : null;
  });
  protected readonly item = computed(() => this.card().comment);
  protected readonly group = computed(() => this.store.group(this.item()));
  protected readonly finer = computed(() => finerLabel(this.item(), this.group()));
  /** Who read it, when its file says so. */
  protected readonly reader = computed(() => {
    const { model, author } = this.item();
    return author === 'ai' && model && !this.byline() && !this.threaded() ? es.settings.modelNames[model] : null;
  });
  protected readonly threaded = computed(() => this.item().thread.length > 0);
  protected readonly resolved = computed(() => this.item().status !== 'open');
  protected readonly confirming = computed(() => this.store.confirming()?.id === this.item().id);
  /** In a thread a quote nothing changes goes in the head, cut to what fits. */
  protected readonly quoteInHead = computed(() => this.threaded() && this.item().proposal === null && !this.resolved() && !this.confirming());
  /** The paragraph of the quote and its change: a proposal the thread changed goes under it, and a quote in the head has none. */
  protected readonly quoteBeforeThread = computed(() => this.resolved() || !(this.item().proposalUpdated || this.quoteInHead()));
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

  protected readonly speaker = speaker;

  constructor() {
    afterRenderEffect(() => {
      if (this.active()) this.element.nativeElement.scrollIntoView({ block: 'nearest' });
    });
  }
}
