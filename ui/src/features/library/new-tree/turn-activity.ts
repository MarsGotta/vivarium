import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import type { TreeTurn } from '../../../engine/bindings';
import { turnActivity } from '../../../rules/library/library';

/** The line above a reply that changed the seed or proposed roots: «Semilla actualizada · 2 raíces propuestas». */
@Component({
  selector: 'vv-turn-activity',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './turn-activity.html',
  styleUrl: './turn-activity.css',
})
export class TurnActivity {
  readonly turn = input.required<TreeTurn>();
  protected readonly line = computed(() => turnActivity(this.turn()));
}
