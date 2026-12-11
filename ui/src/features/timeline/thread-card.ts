import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { TimelineThread } from '../../engine/bindings';

@Component({
  selector: 'vv-timeline-thread-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './thread-card.html',
  styleUrl: './card.css',
})
export class TimelineThreadCard {
  readonly thread = input.required<TimelineThread>();
  readonly openRoot = output<string>();
  protected readonly copy = es.timeline;
  protected readonly state = computed(() => {
    const thread = this.thread();
    if (thread.state === 'closed') return this.copy.stateClosed;
    if (thread.state === 'abandoned') return this.copy.stateAbandoned;
    return thread.waiting ? this.copy.stateWaiting : this.copy.stateOpen;
  });
  protected readonly planted = computed(() => fill(this.copy.plantedIn, { part: this.thread().plantedIn ?? '' }));
  protected readonly opens = computed(() => fill(this.copy.opens, { text: this.thread().opened ?? '' }));
  protected readonly closes = computed(() => fill(this.copy.closes, { text: this.thread().closes ?? '' }));
}
