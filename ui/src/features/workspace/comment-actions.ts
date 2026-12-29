import { ChangeDetectionStrategy, Component, ElementRef, afterRenderEffect, computed, inject, input, viewChild } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CommentCard } from '../../engine/bindings';
import { ChatStore } from '../../state/chat.store';
import { CommentFound } from './comment-found';
import { CommentsStore } from '../../state/comments.store';
import { FoundStore } from '../../state/found.store';
import { heldForm } from '../../state/held-forms';
import { ReadingStore } from '../../state/reading.store';
import { ReviewStore } from '../../state/review.store';
import { WorkStore } from '../../state/work.store';
import { Waits } from '../../shared/waits';

@Component({
  selector: 'vv-comment-actions',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [CommentFound, KiButton, Waits],
  templateUrl: './comment-actions.html',
  styleUrl: './comment-panel.css',
  host: { class: 'review-card-actions' },
})
export class CommentActions {
  readonly card = input.required<CommentCard>();
  private readonly work = inject(WorkStore);
  private readonly composeField = viewChild<ElementRef<HTMLTextAreaElement>>('replyText');
  protected readonly store = inject(CommentsStore);
  protected readonly review = inject(ReviewStore);
  protected readonly reading = inject(ReadingStore);
  protected readonly chat = inject(ChatStore);
  protected readonly copy = es.comments;
  protected readonly retryLabel = es.review.retry;
  /** Her reply while she writes it, or null when its box is closed. */
  protected readonly replying = heldForm<string | null>(() => `reply/${this.item().id}`, () => {
    const [work, branch, comment] = [this.work.work()?.id, this.work.current()?.id, this.item().id];
    const show = async () => {
      if (!work || !branch) return;
      await this.work.openRequested(work, { form: async () => {
        await this.work.openBranch(branch);
        this.work.panelShown.set(true);
        this.store.select(comment);
      } });
    };
    return { name: es.unsaved.where.reply, show };
  }, null);
  protected readonly composing = computed(() => this.replying() !== null);
  protected readonly item = computed(() => this.card().comment);
  protected readonly actionSize = computed(() => this.item().thread.length ? 'xs' : 'sm');
  protected readonly discussionStage = computed(() => this.review.discussionStage(this.item().id));
  protected readonly waiting = computed(() => this.discussionStage() !== null && this.review.busy());
  protected readonly retry = computed(() => {
    const stage = this.discussionStage();
    const pending = this.item().thread.at(-1)?.author === 'author';
    return stage !== 'done' && (pending || (this.privateNote() && stage !== null));
  });
  protected readonly failed = computed(() => {
    const stage = this.discussionStage();
    if (stage === 'cancelled' || stage === 'done' || (stage === null && !this.retry())) return null;
    const model = { model: this.review.name() };
    if (stage === 'integrityError' || stage === 'usageLimit') return fill(es.review[stage], model);
    return fill(this.copy.discussionFailed, model);
  });
  protected readonly privateNote = computed(() => this.item().author === 'author' && this.item().thread.length === 0);
  private readonly found = inject(FoundStore);
  /** The AI says someone speaks of what they do not know yet (board «Alguien habla de más»). */
  protected readonly tooMuch = computed(() => {
    const { author, root } = this.item();
    return author === 'ai' && root !== null && this.found.hides(root);
  });
  protected readonly root = computed(() => {
    const id = this.item().root;
    const catalogue = this.work.roots.catalogue;
    return id && catalogue.hasValue() ? catalogue.value().roots.find((root) => root.id === id) : undefined;
  });

  constructor() {
    afterRenderEffect(() => this.composeField()?.nativeElement.focus());
  }

  protected seeFound(): void {
    this.found.asked.set(this.item().root);
    this.work.knowledgeRequest.set('');
  }

  protected dismiss(): void {
    this.store.confirming.set(this.item());
    this.store.reject(null);
  }

  protected openRoot(id: string): void {
    void this.work.enterRoots(() => this.work.roots.open(id));
  }

  protected async send(words: string | null): Promise<void> {
    if (words !== null && !words.trim()) return;
    if (await this.review.discuss(this.item().id, words)) this.replying.drop();
  }
}
