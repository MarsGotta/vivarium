import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { TimelineThread } from '../../engine/bindings';

/** What the lines and borders mean, and the threads the telling has not named yet. */
@Component({
  selector: 'vv-timeline-legend',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './legend.html',
  styleUrl: './legend.css',
})
export class TimelineLegend {
  readonly threads = input.required<readonly TimelineThread[]>();
  /** The drawing has scenes in lanes. */
  readonly withScenes = input(false);
  protected readonly copy = es.timeline;
  protected readonly scenes = es.storyChecks.timeline;
  protected readonly unplanted = computed(() => {
    const names = this.threads().map((thread) => thread.root.name).join(', ');
    return names ? fill(this.copy.unplanted, { names }) : '';
  });
}
