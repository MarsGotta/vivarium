import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiBadge, KiButton, KiCard, KiIcon, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import type { WorkSummary } from '../../engine/bindings';
import { longPlanned } from '../../rules/planned';
import { plainText } from '../../rules/plain';

@Component({
  selector: 'vv-tree-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiBadge, KiButton, KiCard, KiIcon, KiStatus],
  templateUrl: './tree-card.html',
  styleUrl: './tree-card.css',
})
export class TreeCard {
  readonly work = input.required<WorkSummary>();
  readonly path = input.required<string>();
  readonly opened = output();
  readonly located = output();
  readonly locateError = input(false);
  readonly forgotten = output();
  protected readonly copy = es.library;
  /** The form's label and how many branches the tree has, as the drawing's meta line. */
  protected readonly meta = computed(() => [this.work().formName, this.work().outline].filter(Boolean).join(' · '));
  protected readonly delivery = longPlanned;
  /** What «Dónde estamos» starts with, as plain words: the card does not draw Markdown. */
  protected readonly state = computed(() => plainText(this.work().whereWeAre ?? ''));
  /** The tree's folder next to the space's own, never the whole path of the disk. */
  protected readonly folder = computed(() => `${this.path().split('/').filter(Boolean).pop() ?? ''}/${this.work().id}/`);
}
