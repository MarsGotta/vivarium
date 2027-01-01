import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { BranchNode, Timeline } from '../../../engine/bindings';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { partName } from '../../../rules/story/timeline-days';
import type { TimelineTips } from '../../../rules/story/timeline-tips';
import { Side } from '../../../shared/side';

/** «Aprobada», for a part that is firm without having gone out. */
function approvedState(node: BranchNode | undefined): string | null {
  return node?.firm && node.status !== 'published' ? es.calendar.states.approved[node.level.gender] : null;
}

/** The detail of a part on the chronology: what happens in it, its day, what the story tells there and its scenes. */
@Component({
  selector: 'vv-timeline-part-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Side],
  templateUrl: './part-card.html',
  styleUrl: './card.css',
})
export class TimelinePartCard {
  readonly partId = input.required<string>();
  readonly view = input.required<Timeline>();
  readonly tips = input.required<TimelineTips>();
  readonly closed = output<void>();
  readonly openPart = output<string>();
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = es.timeline;
  protected readonly views = es.views;
  private readonly at = computed(() => this.view().parts.findIndex((part) => part.id === this.partId()));
  protected readonly detail = computed(() => {
    const part = this.view().parts[this.at()];
    if (!part) return null;
    const tips = this.tips();
    return {
      title: partName(part),
      over: part.episode === null ? es.timeline.days.parts : this.view().episodes[part.episode].label,
      line: tips.part(part.id)?.body ?? '',
      day: tips.day(part) || this.copy.days.undated,
      state: part.draft ? this.copy.partDraft : approvedState(this.openWork.work()?.nodes.find((node) => node.id === part.id)) ?? this.copy.partPublished,
    };
  });
  protected readonly events = computed(() => this.view().events.filter((event) => event.toldIn.includes(this.at())).map((event) => event.root.name));
  protected readonly planted = computed(() => this.view().threads.filter((thread) => thread.start === this.at() && !thread.startsBefore).map((thread) => thread.root.name));
  protected readonly scenes = computed(() => this.view().scenes.filter((scene) => scene.part === this.at()).map((scene) => ({ id: scene.index, ...this.tips().scene(scene) })));
}
