import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { DeliveryPlan, StripDay, WhereDay } from '../../../engine/bindings';
import { dayLine } from '../../../rules/documents/where-things';
import { type Unit, bufferLine, headingDay, planHeading, stripLabel, stripState, stripTitle } from '../../../rules/documents/where-we-are';
import { Opens } from '../../../shared/opens';
import { Tip } from '../../../shared/tip';

/**
 * The delivery calendar, from Cuaderno › Entregas: what the plan asks («Una parte al día hasta el 26»), the buffer said
 * calmly, and the days from six days ago to the plan's last one, each drawn by shape: full out, dashed missed, empty planned.
 * Pointing at a day says what came out; a press tells it at the right of the view and a double click opens its part (ComoSeUsa).
 */
@Component({
  selector: 'vv-where-calendar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, Opens, Tip],
  template: `
    <section class="dw-box" [attr.aria-label]="copy.calendar">
      <div class="calendar-head">
        <h2 class="vv-doc-h2">{{ asked() }}</h2>
        <span class="vv-chip buffer"><ki-icon name="hourglass" aria-hidden="true" />{{ buffer() }}</span>
        <span class="vv-meta legend"><span class="key"><span class="vv-st" data-st="pub"></span>{{ legend().published }}</span><span class="key"><span class="vv-st"></span>{{ legend().planned }}</span></span>
      </div>
      <ol class="dw-cal" [attr.aria-label]="label()" [style.grid-template-columns]="columns()">
        @for (day of plan().days; track day.day.date) {
          <li>
            <button type="button" class="vv-plain dw-day" [attr.data-st]="state(day)" [attr.data-out]="out(day) ? '' : null" [attr.aria-label]="title(day)" [attr.aria-pressed]="chosen() === day.day.date"
              [vvTip]="{ title: heading(day.day), body: line(day) }" (click)="picked.emit(day.day.date)" (opens)="opened.emit(day.day.date)"><span class="dw-wd">{{ letter(day) }}</span><span class="dw-n">{{ day.day.day }}</span><span class="dw-pt"></span></button>
          </li>
        }
      </ol>
    </section>
  `,
  styleUrls: ['./where-shared.css', './where-calendar.css'],
})
export class WhereCalendar {
  readonly plan = input.required<DeliveryPlan>();
  readonly today = input.required<WhereDay>();
  readonly unit = input.required<Unit>();
  /** The day whose detail is open. */
  readonly chosen = input<string | null>(null);
  readonly picked = output<string>();
  readonly opened = output<string>();
  protected readonly copy = es.whereView;
  protected readonly asked = computed(() => planHeading(this.plan(), this.unit(), this.today()));
  protected readonly buffer = computed(() => bufferLine(this.plan(), this.unit()));
  protected readonly label = computed(() => stripLabel(this.plan()));
  protected readonly columns = computed(() => `repeat(${this.plan().days.length}, minmax(0, 1fr))`);
  /** The legend in the kit's gender: «publicada», «prevista». */
  protected readonly legend = computed(() => {
    const gender = this.unit().gender;
    return { published: es.badge.published[gender].toLocaleLowerCase('es'), planned: es.calendar.planned[gender].toLocaleLowerCase('es') };
  });
  protected readonly state = stripState;
  protected readonly title = stripTitle;
  protected readonly heading = headingDay;
  protected readonly line = dayLine;
  protected readonly out = (day: StripDay): boolean => day.parts.some((part) => part.published);
  protected readonly letter = (day: StripDay): string => this.copy.letters[day.day.weekday] ?? '';
}
