import { ChangeDetectionStrategy, Component, ElementRef, afterRenderEffect, effect, inject, signal, untracked, viewChild } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { ChatStore } from '../../../state/team/chat.store';
import { EditorBridge } from '../../../state/writing/editor-bridge';
import { CommentsStore } from '../../../state/review/comments.store';
import { ReadingStore } from '../../../state/review/reading.store';
import { ReviewStore } from '../../../state/review/review.store';
import { Waits } from '../../../shared/waits';

const WIDTH = 325;
const GAP = 8;
const EDGE = 16;

/** The box that opens under the highlighted fragment to comment on it, as MenusEscribir.dc.html draws it. */
@Component({
  selector: 'vv-comment-box',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Waits],
  templateUrl: './comment-box.html',
  styleUrl: './comment-box.css',
  host: { '(document:pointerdown)': 'outside($event)' },
})
export class CommentBox {
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  protected readonly store = inject(CommentsStore);
  protected readonly review = inject(ReviewStore);
  protected readonly reading = inject(ReadingStore);
  protected readonly chat = inject(ChatStore);
  private readonly bridge = inject(EditorBridge);
  /** The note is on its way to the AI: the box stays until the answer is asked for, so nothing closes it half way. */
  protected readonly sending = signal(false);
  protected readonly copy = es.comments;
  protected readonly at = signal<{ top: number; left: number } | null>(null);
  private readonly note = viewChild<ElementRef<HTMLTextAreaElement>>('note');
  private readonly box = viewChild<ElementRef<HTMLElement>>('box');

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
    // When the box closes the author goes on typing in the text, at the fragment the comment was about.
    let open = false;
    effect(() => {
      const now = this.store.draft() !== null;
      if (open && !now) untracked(() => this.bridge.editor?.focusCaret());
      open = now;
    });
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

  protected close(): void {
    if (!this.sending()) this.store.dismiss();
  }

  /** A press outside the box closes it while nothing is typed in it; typed words keep it open, so they are never lost by a stray click. */
  protected outside(event: PointerEvent): void {
    const box = this.box()?.nativeElement;
    if (this.sending() || !this.store.draft() || !box || event.composedPath().includes(box)) return;
    if (this.store.draftText().trim() === '') this.close();
  }

  protected async send(text: string): Promise<void> {
    if (!this.review.canDiscuss() || this.reading.busy() || this.chat.running()) return;
    this.sending.set(true);
    try {
      const comment = await this.store.keep(text);
      if (comment) await this.review.discuss(comment, null);
    } finally {
      this.sending.set(false);
    }
  }
}
