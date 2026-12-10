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
  protected readonly lenses: ReviewLens[] = ['craft', 'voice', 'tone', 'continuity', 'norm'];
  protected readonly selected = signal<ReviewLens[]>(this.lenses.filter((lens) => lens !== 'norm'));
  private readonly article = { masculine: 'el', feminine: 'la' } as const;
  private readonly modal = viewChild.required<ElementRef<HTMLDialogElement>>('modal');
  protected readonly title = computed(() => this.store.dialog()?.selection ? this.copy.selectionTitle : fill(this.copy.title, {
    article: agree(this.article, this.branch().level.gender),
    branch: this.branch().label.replace(this.branch().level.noun, this.branch().level.noun.toLocaleLowerCase('es')),
  }));

  constructor() {
    afterNextRender(() => this.modal().nativeElement.showModal());
  }

  protected toggle(lens: ReviewLens): void {
    this.selected.update((selected) => selected.includes(lens)
      ? selected.filter((item) => item !== lens)
      : [...selected, lens]);
  }
}
