import { ChangeDetectionStrategy, Component, inject, input, output } from '@angular/core';
import type { MentionRow } from '../../engine/bindings';
import type { PartTarget } from '../../rules/story/metrics-board';
import { CentreStore } from '../../state/shell/centre.store';
import { MetricsStore } from '../../state/story/metrics.store';
import { WorkKnowledge } from './knowledge/knowledge';
import { WorkMap } from './maps/work-map';
import { MetricsPane } from './metrics/metrics-pane';
import { WorkTimeline } from './timeline/timeline';

/**
 * The story's views of the centre: the metrics, the map, the timeline and who knows what. Their code is no part of the start:
 * it is read once the app is idle, so that a view is there as soon as it is asked for.
 */
@Component({
  selector: 'vv-story-views',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [MetricsPane, WorkKnowledge, WorkMap, WorkTimeline],
  template: `
    @defer (when metrics.view(); prefetch on idle) {
      @if (metrics.view()) {
        <vv-metrics-pane (openRoot)="openRoot.emit($event)" (openPart)="openMetricsPart.emit($event)" (openOutline)="openOutline.emit()" />
      }
    }
    @defer (when centre.view() === 'map'; prefetch on idle) {
      @if (centre.view() === 'map') {
        <vv-map [workId]="workId()" [current]="current()" (openRoot)="openRoot.emit($event)" />
      }
    }
    @defer (when centre.view() === 'timeline'; prefetch on idle) {
      @if (centre.view() === 'timeline') {
        <vv-timeline [workId]="workId()" [current]="current()" (openRoot)="openRoot.emit($event)" (openPart)="openPart.emit($event)"
          (openMention)="openMention.emit($event)" (scopeChanged)="centre.narrowTo($event)" />
      }
    }
    @defer (when centre.view() === 'knowledge'; prefetch on idle) {
      @if (centre.view() === 'knowledge') {
        <vv-who-knows [workId]="workId()" />
      }
    }
  `,
  // Each view takes the whole centre and never more: its own content gives way inside it.
  styles: ':host { display: contents; } vv-metrics-pane, vv-map, vv-timeline, vv-who-knows { flex: 1 1 0; min-width: 0; }',
})
export class StoryViews {
  readonly workId = input.required<string>();
  /** The part that is open, which the map and the timeline mark. */
  readonly current = input<string | null>(null);
  readonly openRoot = output<string>();
  readonly openPart = output<string>();
  readonly openMetricsPart = output<PartTarget>();
  readonly openOutline = output<void>();
  readonly openMention = output<MentionRow>();
  protected readonly centre = inject(CentreStore);
  protected readonly metrics = inject(MetricsStore);
}
