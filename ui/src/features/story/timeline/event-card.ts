import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { TimelineEvent, TimelinePart } from '../../../engine/bindings';
import { Side } from '../../../shared/side';

@Component({
  selector: 'vv-timeline-event-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Side],
  templateUrl: './event-card.html',
  styleUrl: './card.css',
})
export class TimelineEventCard {
  readonly event = input.required<TimelineEvent>();
  readonly parts = input.required<readonly TimelinePart[]>();
  readonly general = input.required<boolean>();
  readonly closed = output<void>();
  readonly openRoot = output<string>();
  readonly openPart = output<string>();
  protected readonly copy = es.timeline;
  protected readonly when = computed(() => {
    const event = this.event();
    if (event.placement === 'words') return fill(this.copy.when, { when: event.when ?? '' });
    return event.when ? this.copy.whenUnread : this.copy.whenMissing;
  });
  protected readonly placing = computed(() => {
    if (this.event().placement === 'words') return '';
    return this.general() ? this.copy.placeable : this.copy.placeableHere;
  });
  protected readonly told = computed(() => this.event().toldIn.map((at) => {
    const part = this.parts()[at];
    return { id: part.id, text: part.draft ? `${part.trail} · ${this.copy.draftPart}` : part.trail };
  }));
}
