import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { WorkCalendar } from './calendar/calendar';

/**
 * Entregas in the centre. Its code is no part of the start: it is read once the app is idle. The calendar is made the first
 * time it is opened and stays after, hidden while it is closed, with no work to read.
 */
@Component({
  selector: 'vv-calendar-view',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [WorkCalendar],
  template: `
    @defer (when workId(); prefetch on idle) {
      <vv-calendar [workId]="workId()" [hidden]="!workId()" (openPart)="openPart.emit($event)" (openChanges)="openChanges.emit($event)"
        (approve)="approve.emit($event)" />
    }
  `,
  styles: ':host { display: contents; } vv-calendar { flex: 1 1 0; min-width: 0; }',
})
export class CalendarView {
  /** The work whose calendar is shown; none while it is closed. */
  readonly workId = input<string | null>(null);
  readonly openPart = output<string>();
  readonly openChanges = output<string>();
  readonly approve = output<string>();
}
