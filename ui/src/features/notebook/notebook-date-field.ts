import { ChangeDetectionStrategy, Component, computed, model, signal } from '@angular/core';
import { KiButton, KiDatePicker, KiIcon } from '@kimen/angular';
import { es } from '../../copy/es';
import { shortWeekday } from '../../rules/dates';

/**
 * The day of an entry: said in short Spanish with its weekday («dom 13 dic»), and chosen in a Kimen date field that opens from it
 * and keeps the day in the form the file keeps (`2026-12-13`).
 */
@Component({
  selector: 'vv-notebook-date-field',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiDatePicker, KiIcon],
  template: `
    @if (open()) {
      <ki-date-picker class="date" locale="es-ES" [label]="copy.date" [value]="date()" [invalidDateLabel]="copy.dateInvalid" [chooseLabel]="copy.dateChoose" [changeLabel]="copy.dateChange" [previousMonthLabel]="copy.datePrevious" [nextMonthLabel]="copy.dateNext" (ki-change)="choose($event)"></ki-date-picker>
    } @else {
      <ki-button class="date-button" variant="secondary" size="sm" [attr.aria-label]="label()" (click)="open.set(true)"><ki-icon slot="start" name="calendar" />{{ words() }}</ki-button>
    }
  `,
  styleUrl: './notebook-date-field.css',
})
export class NotebookDateField {
  readonly date = model('');
  protected readonly copy = es.notebook.entry;
  protected readonly open = signal(false);
  protected readonly words = computed(() => (this.date() ? shortWeekday(this.date()) : this.copy.dateNone));
  /** One name for the button: «Cambiar el día, dom 13 dic», or just «Elegir el día» while there is no day to change. */
  protected readonly label = computed(() => (this.date() ? this.copy.dateChange.replace('{date}', this.words()) : this.copy.dateChoose));

  /** The day the field commits, in the form the file keeps (`2026-12-13`), whatever the field shows. */
  protected choose(event: Event): void {
    const detail = (event as CustomEvent<{ value?: string }>).detail;
    this.date.set(typeof detail?.value === 'string' ? detail.value : (event.currentTarget as HTMLInputElement).value);
    this.open.set(false);
  }
}
