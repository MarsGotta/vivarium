import { ChangeDetectionStrategy, Component, DestroyRef, inject, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { TimelineThread } from '../../engine/bindings';
import type { PlacedThread, TimelineLayout } from '../../rules/timeline';
import { StoryChecksStore } from '../../state/story-checks.store';
import type { Selection } from './selection';

/** The names of the threads, set over the spans they run along. */
@Component({
  selector: 'vv-timeline-threads',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  templateUrl: './threads.html',
  styleUrl: './threads.css',
})
export class TimelineThreads {
  readonly layout = input.required<TimelineLayout>();
  readonly selection = input<Selection | null>(null);
  readonly picked = output<Selection>();
  protected readonly copy = es.timeline;
  protected readonly storyCopy = es.story;
  private readonly checks = inject(StoryChecksStore);

  constructor() {
    this.checks.watch(inject(DestroyRef));
  }

  /** The thread has a setup with no payoff or a payoff with no setup: its span says so beside its name. */
  protected hasGap(thread: TimelineThread): boolean {
    return !!this.checks.setups()?.items.some((item) => item.rootId === thread.root.id);
  }

  protected selected(span: PlacedThread): boolean {
    const selection = this.selection();
    return selection?.kind === 'thread' && selection.id === span.thread.root.id;
  }

  protected state(thread: TimelineThread): string {
    if (thread.state === 'closed') return this.copy.stateClosed;
    if (thread.state === 'abandoned') return this.copy.stateAbandoned;
    return thread.waiting ? this.copy.stateWaiting : this.copy.stateOpen;
  }
}
