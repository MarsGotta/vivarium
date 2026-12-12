import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { EVENT_Y, PART_Y } from '../../rules/timeline';
import { TimelineScenes } from './scenes';
import { TimelineEvents } from './events';
import { TimelineParts } from './parts';
import type { Arrangement, DrawnTimeline, Selection } from './selection';
import { TimelineThreads } from './threads';

/** The drawing: both axes, the lines that join an event to the parts that tell it, the threads' spans, and what sits on them. */
@Component({
  selector: 'vv-timeline-canvas',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, TimelineEvents, TimelineParts, TimelineScenes, TimelineThreads],
  templateUrl: './canvas.html',
  styleUrl: './canvas.css',
})
export class TimelineCanvas {
  readonly drawing = input.required<DrawnTimeline>();
  readonly general = input.required<boolean>();
  readonly selection = input<Selection | null>(null);
  /** The branch open in the editor, when one is. */
  readonly current = input<string | null>(null);
  readonly picked = output<Selection>();
  readonly openPart = output<string>();
  readonly arranged = output<Arrangement>();
  protected readonly copy = es.timeline;
  protected readonly scenesCopy = es.storyChecks.timeline;
  protected readonly geometry = { eventY: EVENT_Y, partY: PART_Y };

  /** The story has nothing to place yet: no event and no scene that says when it happens. */
  protected readonly bare = computed(() => {
    const view = this.drawing().view;
    return view.events.length === 0 && !view.scenes.some((scene) => scene.when !== null);
  });
  /** The part whose scenes the author can open to fill in dates: the open one, else the first. */
  protected readonly scenesPart = computed(() => {
    const parts = this.drawing().view.parts;
    const current = this.current();
    return parts.find((part) => part.id === current)?.id ?? parts[0]?.id ?? null;
  });

  protected lit(event: string): boolean {
    const selection = this.selection();
    return selection?.kind === 'event' && selection.id === event;
  }
}
