import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton, KiButtonGroup } from '@kimen/angular';
import { agree, es, fill } from '../../copy/es';
import type { MapGroup, Timeline } from '../../engine/bindings';
import { MapPicker } from '../maps';

/** The view's controls: the whole story or one chapter of it, as the maps offer. */
@Component({
  selector: 'vv-timeline-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiButtonGroup, MapPicker],
  templateUrl: './bar.html',
  styleUrl: './bar.css',
})
export class TimelineBar {
  readonly view = input.required<Timeline>();
  readonly general = input.required<boolean>();
  readonly groupOption = input<MapGroup>();
  readonly scope = output<string | null>();
  protected readonly copy = es.timeline;
  protected readonly level = computed(() => this.view().groupLevel?.label ?? this.copy.scopeLabel);
  protected readonly hint = computed(() => {
    const level = this.view().groupLevel;
    return level ? fill(agree(this.copy.scopeHint, level.gender), { level: level.noun }) : '';
  });
}
