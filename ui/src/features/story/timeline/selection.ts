import type { Timeline, TimelineEvent } from '../../../engine/bindings';
import type { TimelineLayout } from '../../../rules/story/timeline';

/** What the author has picked on the chronology: an event or a thread, by its root, or a part. */
export interface Selection {
  readonly kind: 'event' | 'thread' | 'part';
  readonly id: string;
}

/** An event the author placed before another one, or last when there is none. */
export interface Arrangement {
  readonly event: TimelineEvent;
  readonly before: string | null;
}

/** The timeline as the view has it and the places the layout gave everything on it. */
export type DrawnTimeline = TimelineLayout & { readonly view: Timeline };
