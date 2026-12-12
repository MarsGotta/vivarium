import { ChangeDetectionStrategy, Component, DestroyRef, computed, inject, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { TimelineThread } from '../../engine/bindings';
import { setupText } from '../../rules/story';
import { StoryChecksStore } from '../../state/story-checks.store';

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
  protected readonly storyCopy = es.story;
  private readonly checks = inject(StoryChecksStore);
  /** A setup with no payoff, or a payoff with no setup, that the story's check found for this thread. */
  protected readonly gap = computed(() => {
    const found = this.checks.setups()?.items.find((item) => item.rootId === this.thread().root.id);
    return found ? { text: setupText(found), quote: found.quote ? fill(this.storyCopy.quote, { quote: found.quote }) : null } : null;
  });
  protected readonly state = computed(() => {
    const thread = this.thread();
    if (thread.state === 'closed') return this.copy.stateClosed;
    if (thread.state === 'abandoned') return this.copy.stateAbandoned;
    return thread.waiting ? this.copy.stateWaiting : this.copy.stateOpen;
  });
  constructor() {
    this.checks.watch(inject(DestroyRef));
  }

  protected readonly planted = computed(() => fill(this.copy.plantedIn, { part: this.thread().plantedIn ?? '' }));
  protected readonly opens = computed(() => fill(this.copy.opens, { text: this.thread().opened ?? '' }));
  protected readonly closes = computed(() => fill(this.copy.closes, { text: this.thread().closes ?? '' }));
}
