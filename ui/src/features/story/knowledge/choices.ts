import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiIcon, KiTextarea } from '@kimen/angular';
import { discoveries as copy } from '../../../copy/discoveries';
import type { DiscoveryClue } from '../../../engine/bindings';
import type { Choice } from '../../../rules/story/discoveries-panel';
import { OneStop } from '../../../shared/one-stop';

/** Where the moment can go, what the person thinks until then and what is already let drop. */
@Component({
  selector: 'vv-discovery-choices',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiTextarea, OneStop],
  templateUrl: './choices.html',
  styleUrl: './panel.css',
})
export class DiscoveryChoices {
  readonly at = input.required<{ ask: string; choices: readonly Choice[]; at: number | null; more: boolean; until: string; believes: string }>();
  readonly clues = input.required<readonly DiscoveryClue[]>();
  readonly label = input.required<(part: number | null) => string>();
  readonly placed = output<Choice | null>();
  readonly all = output<void>();
  readonly believed = output<Event>();
  readonly part = output<number>();
  protected readonly copy = copy;
}
