import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { agree, es, fill } from '../../../copy/es';
import type { MapGroup, Timeline, TimeScale } from '../../../engine/bindings';
import { SCALES } from '../../../rules/story/time-scale';
import { MapPicker } from '../maps';
import { Segments, type Segment } from '../../../shared/segments';

/** The view's controls: the two orders, one chip for the whole work or one chapter of it, and what the axis spans. */
@Component({
  selector: 'vv-timeline-bar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [MapPicker, Segments],
  templateUrl: './bar.html',
  styleUrl: './bar.css',
})
export class TimelineBar {
  readonly view = input.required<Timeline>();
  readonly general = input.required<boolean>();
  readonly groupOption = input<MapGroup>();
  readonly mode = input<'story' | 'telling'>('story');
  /** What the axis spans and how many parts it places by order, at the right (Cronologia). */
  readonly meta = input('');
  /** The scale of the marks; none while nothing is dated. */
  readonly scale = input<TimeScale | null>(null);
  readonly scaleChosen = output<TimeScale>();
  readonly scope = output<string | null>();
  readonly modeChosen = output<'story' | 'telling'>();
  protected readonly copy = es.timeline;
  protected readonly spans: readonly Segment<TimeScale>[] = SCALES.map((value) => ({ value, label: es.timeline.scales[value] }));
  protected readonly orders: readonly Segment<'story' | 'telling'>[] = [{ value: 'story', label: es.timeline.story }, { value: 'telling', label: es.timeline.telling }];
  protected readonly level = computed(() => this.view().groupLevel?.label ?? this.copy.scopeLabel);
  protected readonly hint = computed(() => {
    const level = this.view().groupLevel;
    return level ? fill(agree(this.copy.scopeHint, level.gender), { level: level.noun }) : '';
  });
}
