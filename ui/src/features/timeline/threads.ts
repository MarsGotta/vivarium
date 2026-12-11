import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import type { TimelineThread } from '../../engine/bindings';
import type { PlacedThread, TimelineLayout } from '../../rules/timeline';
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
