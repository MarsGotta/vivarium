import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiBadge, KiButton, KiCard, KiIcon, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import type { WorkSummary } from '../../engine/bindings';
import { longPlanned } from '../../rules/planned';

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
  protected readonly delivery = longPlanned;
}
