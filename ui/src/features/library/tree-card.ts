import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiBadge, KiButton, KiCard, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import type { WorkSummary } from '../../engine/bindings';
import { cardState, followingLine, resumeLabel } from '../../rules/library';
import { shortPlannedLine } from '../../rules/planned';
import { markdownLine } from '../../rules/markdown';

@Component({
  selector: 'vv-tree-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, KiCard, KiStatus],
  templateUrl: './tree-card.html',
  styleUrl: './tree-card.css',
})
export class TreeCard {
  readonly work = input.required<WorkSummary>();
  readonly path = input.required<string>();
  readonly opened = output();
  readonly located = output();
  readonly locateError = input(false);
  /** The tree in progress, drawn large with the way back in at its side. */
  readonly featured = input(false);
  readonly forgotten = output();
  protected readonly copy = es.library;
  /** The form's label and how many branches the tree has on the large card; how many alone in the grid (PropBiblioteca). */
  protected readonly meta = computed(() => [this.featured() ? this.work().formName : null, this.work().outline].filter(Boolean).join(' · '));
  /** «Sigues en 8 · Aida (III)», or «Sigues en «Cachorro»». */
  protected readonly following = computed(() => {
    const followed = this.work().followed;
    return followed ? followingLine(followed) : null;
  });
  protected readonly delivery = shortPlannedLine;
  /** What «Dónde estamos» starts with, as plain words: the card does not draw Markdown. */
  protected readonly state = computed(() => cardState(markdownLine(this.work().whereWeAre ?? '')));
  /** «Seguir en la parte (III)», «Seguir en «Una incómoda verdad»»: where the button leads. */
  protected readonly resumeLabel = computed(() => resumeLabel(this.work().followed));
  /** The tree's folder next to the space's own, never the whole path of the disk. */
  protected readonly folder = computed(() => `${this.path().split('/').filter(Boolean).pop() ?? ''}/${this.work().id}/`);
}
