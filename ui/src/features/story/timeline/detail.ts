import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import type { Timeline } from '../../../engine/bindings';
import { TimelineEventCard } from './event-card';
import type { TimelineTips } from '../../../rules/story/timeline-tips';
import { TimelinePartCard } from './part-card';
import type { Selection } from './selection';
import { TimelineThreadCard } from './thread-card';

/** The detail of what the author picked, at the right: the event, the thread or the part, with the way to it. */
@Component({
  selector: 'vv-timeline-detail',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [TimelineEventCard, TimelinePartCard, TimelineThreadCard],
  templateUrl: './detail.html',
  styles: ':host { display: contents; }',
})
export class TimelineDetail {
  readonly view = input.required<Timeline>();
  readonly general = input.required<boolean>();
  readonly selection = input<Selection | null>(null);
  readonly tips = input.required<TimelineTips>();
  readonly closed = output<void>();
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
  protected readonly part = computed(() => {
    const selection = this.selection();
    return selection?.kind === 'part' && this.view().parts.some((part) => part.id === selection.id) ? selection.id : undefined;
  });
}
