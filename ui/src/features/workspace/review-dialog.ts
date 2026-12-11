import { ChangeDetectionStrategy, Component, ElementRef, afterNextRender, computed, inject, input, signal, viewChild } from '@angular/core';
import { KiButton, KiCheckbox, KiCheckboxGroup } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { BranchView, ReviewLens } from '../../engine/bindings';
import { ReviewStore } from '../../state/review.store';

@Component({
  selector: 'vv-review-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiCheckbox, KiCheckboxGroup],
  templateUrl: './review-dialog.html',
  styleUrl: './review-dialog.css',
})
export class ReviewDialog {
  readonly branch = input.required<BranchView>();
  protected readonly store = inject(ReviewStore);
  protected readonly copy = es.review;
  readonly lenses = input.required<ReviewLens[]>();
  private readonly omitted = signal<string[]>([]);
  protected readonly selected = computed(() => this.lenses().map(({ id }) => id).filter((id) => !this.omitted().includes(id)));
  private readonly article = { masculine: 'el', feminine: 'la' } as const;
  private readonly modal = viewChild.required<ElementRef<HTMLDialogElement>>('modal');
  protected readonly title = computed(() => this.store.dialog()?.selection ? this.copy.selectionTitle : fill(this.copy.title, {
    article: agree(this.article, this.branch().level.gender),
    branch: this.branch().label.replace(this.branch().level.noun, this.branch().level.noun.toLocaleLowerCase('es')),
  }));

  constructor() {
    afterNextRender(() => this.modal().nativeElement.showModal());
  }

  protected toggle(id: string): void {
    this.omitted.update((omitted) => omitted.includes(id) ? omitted.filter((item) => item !== id) : [...omitted, id]);
  }
}
