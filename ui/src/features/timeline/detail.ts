import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import type { Timeline } from '../../engine/bindings';
import { TimelineEventCard } from './event-card';
import type { Selection } from './selection';
import { TimelineThreadCard } from './thread-card';

/** The card of what the author picked: the event or the thread, with the way to its root. */
@Component({
  selector: 'vv-timeline-detail',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [TimelineEventCard, TimelineThreadCard],
  templateUrl: './detail.html',
})
export class TimelineDetail {
  readonly view = input.required<Timeline>();
  readonly general = input.required<boolean>();
  readonly selection = input<Selection | null>(null);
  readonly openRoot = output<string>();
  readonly openPart = output<string>();
  protected readonly event = computed(() => {
    const selection = this.selection();
    return selection?.kind === 'event' ? this.view().events.find((event) => event.root.id === selection.id) : undefined;
  });
  protected readonly thread = computed(() => {
    const selection = this.selection();
    return selection?.kind === 'thread' ? this.view().threads.find((thread) => thread.root.id === selection.id) : undefined;
  });
}
