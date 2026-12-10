import { ChangeDetectionStrategy, Component, ElementRef, afterRenderEffect, computed, inject, input } from '@angular/core';
import { KiBadge, KiButton, KiButtonGroup } from '@kimen/angular';
import { es } from '../../copy/es';
import type { CommentCard as Card } from '../../engine/bindings';
import { WorkStore } from '../../state/work.store';
import { CommentsStore } from '../../state/comments.store';

@Component({
  selector: 'vv-comment-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, KiButtonGroup],
  templateUrl: './comment-card.html',
  styleUrl: './comment-panel.css',
  host: { '[class.review-card]': 'true', '[class.review-active]': 'active()', '[class.review-state]': 'resolved() || confirming()' },
})
export class CommentCard {
  readonly card = input.required<Card>();
  private readonly element = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly work = inject(WorkStore);
  protected readonly root = computed(() => {
    const id = this.item().root;
    const catalogue = this.work.roots.catalogue;
    return id && catalogue.hasValue() ? catalogue.value().roots.find((root) => root.id === id) : undefined;
  });
  protected readonly store = inject(CommentsStore);
  protected readonly copy = es.comments;
  protected readonly item = computed(() => this.card().comment);
  protected readonly resolved = computed(() => this.item().status !== 'open');
  protected readonly confirming = computed(() => this.store.confirming() === this.item().id);
  protected readonly active = computed(() => this.store.active() === this.item().id && !this.resolved() && !this.confirming());
  protected readonly byline = computed(() => {
    if (this.confirming()) return this.copy.rejectTitle;
    const { status, author } = this.item();
    if (status === 'accepted') return this.copy.accepted;
    if (status === 'rejected') return this.copy.rejected;
    return author === 'author' ? this.copy.own : '';
  });
  protected readonly failure = computed(() => {
    const error = this.store.failure();
    return error?.id === this.item().id ? this.copy[error.kind] : '';
  });

  protected openRoot(id: string): void {
    void this.work.enterRoots(() => this.work.roots.open(id));
  }

  constructor() {
    afterRenderEffect(() => {
      if (this.active()) this.element.nativeElement.scrollIntoView({ block: 'nearest' });
    });
  }
}
