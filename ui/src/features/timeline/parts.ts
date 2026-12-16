import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { TimelinePart } from '../../engine/bindings';
import { PART_Y, type TimelineLayout } from '../../rules/timeline';
import { partShort } from '../../rules/timeline-days';

/** The parts on the telling's axis, in the order they are told, with the chapter each sits in. */
@Component({
  selector: 'vv-timeline-parts',
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './parts.html',
  styleUrl: './parts.css',
})
export class TimelineParts {
  readonly layout = input.required<TimelineLayout>();
  /** The part in progress (the open one, else «Sigues en»): marked here as «En la historia» marks it (fix pass T14). */
  readonly current = input<string | null>(null);
  readonly openPart = output<string>();
  protected readonly y = PART_Y;

  /** «8 (III)»: the chapter's number and the part's numeral, readable on a short pill. */
  protected short(part: TimelinePart): string {
    return partShort(part);
  }

  /** A chapter's label, or only its number when the parts are short pills and the label would not fit under them. */
  protected chapterText(label: string): string {
    return this.layout().compact ? /^\s*(\d+)/u.exec(label)?.[1] ?? label : label;
  }

  protected label(part: TimelinePart): string {
    const label = fill(es.timeline.openPart, { part: part.trail });
    return part.draft ? `${label} · ${es.timeline.draftPart}` : label;
  }
}
