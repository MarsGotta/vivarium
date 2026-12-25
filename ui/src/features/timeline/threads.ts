import { ChangeDetectionStrategy, Component, DestroyRef, inject, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { TimelineThread } from '../../engine/bindings';
import type { PlacedThread, TimelineLayout } from '../../rules/timeline';
import { threadState, type TimelineTips } from '../../rules/timeline-tips';
import { Opens } from '../../shared/opens';
import { Tip } from '../../shared/tip';
import { StoryChecksStore } from '../../state/story-checks.store';
import type { Selection } from './selection';

/** The air between a pinned name and the left edge of what shows, and the room a name keeps before its bar ends. */
const EDGE = 24;
const LABEL_ROOM = 240;

/** The names of the threads, set over the spans they run along. */
@Component({
  selector: 'vv-timeline-threads',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, Opens, Tip],
  templateUrl: './threads.html',
  styleUrl: './threads.css',
})
export class TimelineThreads {
  readonly layout = input.required<TimelineLayout>();
  readonly selection = input<Selection | null>(null);
  readonly tips = input.required<TimelineTips>();
  readonly picked = output<Selection>();
  readonly openRoot = output<string>();
  protected readonly copy = es.timeline;
  protected readonly storyCopy = es.story;
  private readonly checks = inject(StoryChecksStore);

  constructor() {
    this.checks.watch(inject(DestroyRef));
  }

  /** The thread has a setup with no payoff or a payoff with no setup: a calm mark beside its name says so (setups-4). */
  protected hasGap(thread: TimelineThread): boolean {
    return !!this.checks.setups()?.items.some((item) => item.rootId === thread.root.id);
  }

  protected selected(span: PlacedThread): boolean {
    const selection = this.selection();
    return selection?.kind === 'thread' && selection.id === span.thread.root.id;
  }

  /**
   * Where a thread's name sits: at its start, or at the left edge of what shows while the telling is scrolled past it, never
   * beyond its end, so that a bar always carries its name and state whatever the scroll (fix pass T6). `--scrolled` is set by
   * the canvas.
   */
  protected labelLeft(span: PlacedThread): string {
    const last = Math.max(span.from, span.to - LABEL_ROOM);
    return `clamp(${span.from}px, calc(var(--scrolled, 0px) + ${EDGE}px), ${last}px)`;
  }

  protected state(thread: TimelineThread): string {
    return threadState(thread);
  }
}
