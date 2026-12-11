import { ChangeDetectionStrategy, Component, ElementRef, afterRenderEffect, effect, inject, signal, untracked, viewChild } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { ChatStore } from '../../state/chat.store';
import { CommentsStore } from '../../state/comments.store';
import { ReviewStore } from '../../state/review.store';

const WIDTH = 325;
const GAP = 8;
const EDGE = 16;

/** The box that opens under the highlighted fragment to comment on it, as MenusEscribir.dc.html draws it. */
@Component({
  selector: 'vv-comment-box',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './comment-box.html',
  styleUrl: './comment-box.css',
})
export class CommentBox {
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly store = inject(CommentsStore);
  protected readonly review = inject(ReviewStore);
  protected readonly chat = inject(ChatStore);
  protected readonly copy = es.comments;
  protected readonly at = signal<{ top: number; left: number } | null>(null);
  private readonly note = viewChild<ElementRef<HTMLTextAreaElement>>('note');

  constructor() {
    effect(() => {
      const draft = this.store.draft();
      untracked(() => this.at.set(draft ? this.under() : null));
    });
    // The highlight is drawn by the editor in this same pass, so the box is placed once it is there.
    afterRenderEffect(() => {
      if (this.store.draft()) untracked(() => this.at.set(this.under()));
    });
    afterRenderEffect(() => this.note()?.nativeElement.focus());
  }

  /** Under the selection the author made, measured while it is still there. */
  private under(): { top: number; left: number } {
    const pane = this.root.nativeElement.closest<HTMLElement>('.pane');
    const marks = pane?.querySelectorAll('.vv-select');
    const last = marks?.item(marks.length - 1);
    const first = marks?.item(0);
    if (!pane || !first || !last) return { top: 120, left: 0 };
    const rect = { bottom: last.getBoundingClientRect().bottom, left: first.getBoundingClientRect().left };
    const frame = pane.getBoundingClientRect();
    return {
      top: rect.bottom - frame.top + pane.scrollTop + GAP,
      left: Math.max(0, Math.min(rect.left - frame.left, frame.width - WIDTH - EDGE)),
    };
  }

  protected async send(text: string): Promise<void> {
    if (!this.review.canDiscuss() || this.review.busy() || this.chat.running()) return;
    const comment = await this.store.keep(text);
    if (comment) await this.review.discuss(comment, null);
  }
}
