import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiIcon, KiMenu, KiMenuGroup, KiMenuItem } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { type CommentGroup, readLine } from '../../../rules/review/review';
import { CommentsStore } from '../../../state/review/comments.store';
import { ReadingNotice } from '../readings/reading-notice';
import { ReadingStore } from '../../../state/review/reading.store';
import { EditorSessionStore } from '../../../state/writing/editor-session.store';
import { CommentList } from './comment-list';
import { DetachedComment } from './detached-comment';

@Component({
  selector: 'vv-comment-panel',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiMenu, KiMenuGroup, KiMenuItem, CommentList, DetachedComment, ReadingNotice],
  templateUrl: './comment-panel.html',
  styleUrl: './comment-panel.css',
  host: { class: 'review-panel' },
})
export class CommentPanel {
  protected readonly store = inject(CommentsStore);
  private readonly session = inject(EditorSessionStore);
  private readonly readings = inject(ReadingStore);
  protected pickGroup(event: Event): void {
    this.store.toggleGroup((event as CustomEvent<{ value: string }>).detail.value);
  }

  /** «Leída hoy, 14:41». */
  protected readonly readAt = computed(() => {
    const [last, part] = [this.readings.lastRead(), this.session.current()];
    return last && part ? readLine(last, part.level.gender, Date.now() / 1000, true) : null;
  });

  /** «Historia · 1». */
  protected chip({ id, label }: CommentGroup): string {
    return fill(this.copy.count, { label, n: String(this.store.counts().get(id) ?? 0) });
  }

  protected readonly copy = es.comments;

  protected readonly openLine = computed(() => {
    if (!this.store.cards()?.length) return this.copy.empty;
    const count = this.store.openCount();
    return count === 1 ? this.copy.openOne : this.copy.openMany.replace('{count}', String(count));
  });

  protected readonly detachedLine = computed(() => {
    const count = this.store.detached().length;
    return count === 1 ? this.copy.detachedOne : this.copy.detachedMany.replace('{count}', String(count));
  });
}
