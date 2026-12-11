import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { TimelinePart } from '../../engine/bindings';
import { PART_Y, type TimelineLayout } from '../../rules/timeline';

/** The parts on the telling's axis, in the order they are told, with the chapter each sits in. */
@Component({
  selector: 'vv-timeline-parts',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './parts.html',
  styleUrl: './parts.css',
})
export class TimelineParts {
  readonly layout = input.required<TimelineLayout>();
  readonly openPart = output<string>();
  protected readonly y = PART_Y;

  protected label(part: TimelinePart): string {
    const label = fill(es.timeline.openPart, { part: part.trail });
    return part.draft ? `${label} · ${es.timeline.draftPart}` : label;
  }
}
