import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton, KiDialog, KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuItem } from '@kimen/angular';
import { es } from '../../copy/es';
import type { CommentCard as Card } from '../../engine/bindings';
import { CommentsStore } from '../../state/comments.store';
import { Waits } from '../../shared/waits';

/**
 * A comment's overflow menu, as EstadosRevision draws it: go to the fragment, copy the quote, mark it resolved, and
 * delete its record (after asking). Nothing here touches the author's prose.
 */
@Component({
  selector: 'vv-comment-menu',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDialog, KiDivider, KiIcon, KiIconButton, KiMenu, KiMenuItem, Waits],
  templateUrl: './comment-menu.html',
  host: { style: 'display: contents' },
})
export class CommentMenu {
  readonly card = input.required<Card>();
  /** Whether the menu is on offer: not while the comment is being decided, nor once it is decided. */
  readonly shown = input(true);
  protected readonly store = inject(CommentsStore);
  protected readonly copy = es.comments;
  protected readonly id = computed(() => this.card().comment.id);
  /** «Borrar comentario» asks first: the comment's record goes, and the prose is never touched. */
  protected readonly asking = signal(false);

  /** What the card's menu chose. */
  protected chose(event: Event): void {
    const { value } = (event as CustomEvent<{ value: string }>).detail;
    const card = this.card();
    switch (value) {
      case 'go': this.store.select(card.comment.id); break;
      case 'copy': void navigator.clipboard?.writeText(card.comment.quote).catch(() => undefined); break;
      case 'resolve': this.store.resolve(card); break;
      case 'delete': this.asking.set(true); break;
    }
  }

  protected async remove(): Promise<void> {
    if (await this.store.remove(this.card())) this.asking.set(false);
  }
}
