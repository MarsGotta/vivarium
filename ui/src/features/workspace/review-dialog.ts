import { ChangeDetectionStrategy, Component, computed, inject, input, resource, signal } from '@angular/core';
import { KiButton, KiCheckbox, KiCheckboxGroup, KiDialog } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { BranchView, ReviewLens } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { ReviewStore } from '../../state/review.store';
import { GuideChecklist } from '../documents';

/**
 * Revisar: the lenses of the review, and under them, when the practice guide has one, «Antes de publicar, mírate esto», the
 * guide's own list (DocGuia: «sale en Revisar»). A tick there is a tick in the guide's text.
 */
@Component({
  selector: 'vv-review-dialog',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiCheckbox, KiCheckboxGroup, KiDialog, GuideChecklist],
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
    branch: this.branch().reference,
  }));

  protected readonly guideCopy = es.guideView;
  private readonly engine = inject(Engine);
  private readonly read = signal(0);
  /** The practice guide's list before publishing, when the space has a guide that writes one. */
  protected readonly guide = resource({
    params: () => ({ read: this.read() }),
    loader: async () => {
      const data = await this.engine.guideView();
      const list = data.view.kind === 'guide' ? data.view.guide.checklist : null;
      return list ? { list, revision: data.revision } : null;
    },
  });
  protected readonly checklist = computed(() => (this.guide.hasValue() ? this.guide.value() : null));

  protected reread(): void {
    this.read.update((value) => value + 1);
  }

  protected toggle(id: string): void {
    this.flipped.update((flipped) => flipped.includes(id) ? flipped.filter((item) => item !== id) : [...flipped, id]);
  }

  /** A lens the check does is named with that, as the artboard draws «Norma · se hace al comprobar». */
  protected label(lens: ReviewLens): string {
    return lens.atCheck ? fill(this.copy.atCheck, { label: lens.label }) : lens.label;
  }
}
