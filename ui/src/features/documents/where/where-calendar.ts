import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { DeliveryPlan, StripDay, WhereDay } from '../../../engine/bindings';
import { type Unit, bufferLine, planHeading, stripLabel, stripState, stripTitle } from '../../../rules/where-we-are';

/**
 * The delivery calendar, from Cuaderno › Entregas: what the plan asks («Una parte al día hasta el 27»), the buffer said
 * calmly, and the days from six days ago to the plan's last one, each drawn by shape: full out, dashed missed, empty planned.
 */
@Component({
  selector: 'vv-where-calendar',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon],
  template: `
    <section class="dw-box" [attr.aria-label]="copy.calendar">
      <div class="calendar-head">
        <h2 class="vv-doc-h2">{{ heading() }}</h2>
        <span class="vv-chip buffer"><ki-icon name="hourglass" aria-hidden="true" />{{ buffer() }}</span>
        <span class="vv-meta legend"><span class="key"><span class="vv-st" data-st="pub"></span>{{ legend().published }}</span><span class="key"><span class="vv-st"></span>{{ legend().planned }}</span></span>
      </div>
      <ol class="dw-cal" [attr.aria-label]="label()" [style.grid-template-columns]="columns()">
        @for (day of plan().days; track day.day.date) {
          <li class="dw-day" [attr.data-st]="state(day)" [attr.data-out]="day.published ? '' : null" [attr.title]="title(day)"><span class="dw-wd">{{ letter(day) }}</span><span class="dw-n">{{ day.day.day }}</span><span class="dw-pt"></span></li>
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
  protected readonly copy = es.whereView;
  protected readonly heading = computed(() => planHeading(this.plan(), this.unit(), this.today()));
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
  protected readonly letter = (day: StripDay): string => this.copy.letters[day.day.weekday] ?? '';
}
