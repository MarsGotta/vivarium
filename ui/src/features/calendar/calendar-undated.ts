import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { es } from '../../copy/es';
import type { CalendarEntry } from '../../engine/bindings';

/** The parts that are approved and have no day yet, as a list under the month. */
@Component({
  selector: 'vv-calendar-undated',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    @if (entries().length > 0) {
      <section class="undated" [attr.aria-label]="copy.undated">
        <h2 class="month-title">{{ copy.undated }}</h2>
        <div class="list">
          @for (entry of entries(); track entry.branchId) {
            <button type="button" class="entry wide" [attr.data-shown]="shown()(entry)" [attr.data-state]="entry.status" [attr.aria-label]="name()(entry)" (click)="opened.emit(entry.branchId)">
              <span class="entry-label">{{ entry.label }}</span>
              <span class="entry-state-wide">{{ state()(entry) }}</span>
            </button>
          }
        </div>
      </section>
    }
  `,
  styleUrl: './calendar-undated.css',
})
export class CalendarUndated {
  readonly entries = input.required<readonly CalendarEntry[]>();
  readonly shown = input.required<(entry: CalendarEntry) => string>();
  readonly state = input.required<(entry: CalendarEntry) => string>();
  readonly name = input.required<(entry: CalendarEntry) => string>();
  readonly opened = output<string>();
  protected readonly copy = es.calendar;
}
