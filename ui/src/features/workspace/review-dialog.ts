import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton, KiCheckbox, KiCheckboxGroup, KiDialog } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { BranchView, ReviewLens } from '../../engine/bindings';
import { ReviewStore } from '../../state/review.store';

@Component({
  selector: 'vv-review-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiCheckbox, KiCheckboxGroup, KiDialog],
  templateUrl: './review-dialog.html',
  styleUrl: './review-dialog.css',
})
export class ReviewDialog {
  readonly branch = input.required<BranchView>();
  protected readonly store = inject(ReviewStore);
  protected readonly copy = es.review;
  readonly lenses = input.required<ReviewLens[]>();
  /** The lenses whose choice the author flipped: every lens is on at first, except the one the check does. */
  private readonly flipped = signal<string[]>([]);
  protected readonly selected = computed(() => this.lenses()
    .filter(({ id, atCheck }) => !atCheck !== this.flipped().includes(id)).map(({ id }) => id));
  private readonly article = { masculine: 'el', feminine: 'la' } as const;
  protected readonly title = computed(() => this.store.dialog()?.selection ? this.copy.selectionTitle : fill(this.copy.title, {
    article: agree(this.article, this.branch().level.gender),
    branch: this.branch().label.replace(this.branch().level.noun, this.branch().level.noun.toLocaleLowerCase('es')),
  }));

  protected toggle(id: string): void {
    this.flipped.update((flipped) => flipped.includes(id) ? flipped.filter((item) => item !== id) : [...flipped, id]);
  }

  /** A lens the check does is named with that, as the artboard draws «Norma · se hace al comprobar». */
  protected label(lens: ReviewLens): string {
    return lens.atCheck ? fill(this.copy.atCheck, { label: lens.label }) : lens.label;
  }
}
