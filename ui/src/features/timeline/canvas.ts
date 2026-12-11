import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { es } from '../../copy/es';
import { EVENT_Y, PART_Y, THREADS_Y } from '../../rules/timeline';
import { TimelineEvents } from './events';
import { TimelineParts } from './parts';
import type { Arrangement, DrawnTimeline, Selection } from './selection';
import { TimelineThreads } from './threads';

/** The drawing: both axes, the lines that join an event to the parts that tell it, the threads' spans, and what sits on them. */
@Component({
  selector: 'vv-timeline-canvas',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [TimelineEvents, TimelineParts, TimelineThreads],
  templateUrl: './canvas.html',
  styleUrl: './canvas.css',
})
export class TimelineCanvas {
  readonly drawing = input.required<DrawnTimeline>();
  readonly general = input.required<boolean>();
  readonly selection = input<Selection | null>(null);
  readonly picked = output<Selection>();
  readonly openPart = output<string>();
  readonly arranged = output<Arrangement>();
  protected readonly copy = es.timeline;
  protected readonly geometry = { eventY: EVENT_Y, partY: PART_Y, threadsY: THREADS_Y };

  protected lit(event: string): boolean {
    const selection = this.selection();
    return selection?.kind === 'event' && selection.id === event;
  }
}
