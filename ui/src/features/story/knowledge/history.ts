import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { discoveries as copy } from '../../../copy/discoveries';
import type { Coming, Told } from '../../../rules/story/discoveries-panel';

/** What has happened with a secret, each with its sentence, and what is left to decide. */
@Component({
  selector: 'vv-discovery-history',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './history.html',
  styleUrl: './panel.css',
})
export class DiscoveryHistory {
  readonly told = input.required<{ past: readonly Told[]; coming: readonly Coming[] }>();
  /** A work of who reads alone speaks of what is missing. */
  readonly open = input(false);
  readonly part = output<number>();
  readonly choose = output<string>();
  protected readonly copy = copy;
}
