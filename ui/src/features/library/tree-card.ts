import { ChangeDetectionStrategy, Component, computed, inject, input, output, viewChild } from '@angular/core';
import { KiButton, KiCard, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import type { WorkSummary } from '../../engine/bindings';
import { cardState, followingLine, resumeLabel, treeLine } from '../../rules/library/library';
import { markdownLine } from '../../rules/markdown';
import { shortPlannedLine } from '../../rules/publishing/planned';
import { TreesStore } from '../../state/library/trees.store';
import { TreeMenu } from './tree-menu';
import { TreeName } from './tree-name';
import { TreeStateButton } from './tree-state';

/** A tree as a card, large for the one in progress (Biblioteca), or the card of one whose folder is lost. */
@Component({
  selector: 'vv-tree-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiCard, KiStatus, TreeMenu, TreeName, TreeStateButton],
  templateUrl: './tree-card.html',
  styleUrl: './tree-card.css',
  host: { '(contextmenu)': 'menu()?.show($event)', '(keydown)': 'menu()?.key($event)' },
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
  protected readonly menu = viewChild(TreeMenu);
  private readonly trees = inject(TreesStore);
  protected readonly copy = es.library;
  protected readonly line = computed(() => treeLine(this.work(), this.featured()));
  protected readonly following = computed(() => followingLine(this.work()));
  protected readonly delivery = shortPlannedLine;
  /** What «Dónde estamos» starts with, as plain words: the card does not draw Markdown. */
  protected readonly whereWeAre = computed(() => cardState(markdownLine(this.work().whereWeAre ?? '')));
  protected readonly resume = computed(() => resumeLabel(this.work().followed));
  /** The tree's folder next to the space's own, never the whole path of the disk. */
  protected readonly folder = computed(() => `${this.path().split('/').filter(Boolean).pop() ?? ''}/${this.work().id}/`);

  protected begin(): void {
    void this.trees.setState(this.work(), 'writing');
  }
}
