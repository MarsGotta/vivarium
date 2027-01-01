import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { es } from '../../../copy/es';
import { daysWritten, dayTitle } from '../../../rules/publishing/deliveries';

/** A day written as she says it («viernes», «22»), with the ones it may be under it: a day to come, or one that went by. */
@Component({
  selector: 'vv-day-field',
  changeDetection: ChangeDetectionStrategy.OnPush,
  template: `
    <form (submit)="chooseFirst($event)">
      <input class="vv-ar-inp" [attr.aria-label]="gone() ? copy.whichDay : copy.write" [placeholder]="gone() ? copy.goneHint : copy.writeHint" [value]="written()" (input)="write($event)" />
    </form>
    <div class="suggested vv-pop">
      @for (suggestion of suggestions(); track suggestion.day) {
        <button type="button" class="vv-mi" [attr.data-active]="$first ? '' : null" (click)="chosen.emit(suggestion.day)">{{ suggestion.label }}@if (suggestion.free) { <span class="vv-mi-key">{{ copy.free }}</span> }</button>
      }
      @if (droppable() && written() !== '') {
        <button type="button" class="vv-mi" (click)="chosen.emit(null)">{{ copy.none }}</button>
      }
    </div>
  `,
  styles: `
    :host { display: flex; flex-direction: column; gap: 6px; }
    form { display: flex; }
    input { flex: 1; min-width: 0; font: inherit; color: inherit; }
    input:focus-visible { outline: 2px solid var(--vv-moss); outline-offset: 1px; }
    .suggested { display: flex; flex-direction: column; padding: 4px; }
    .suggested:empty { display: none; }
  `,
})
export class DayField {
  readonly today = input.required<string>();
  /** Whether the day is one that went by, today at the latest. */
  readonly gone = input(false);
  /** The days that already hold a part, to say which of the ones suggested are free. */
  readonly taken = input<ReadonlySet<string> | null>(null);
  /** Whether it can also be left with no day. */
  readonly droppable = input(false);
  readonly chosen = output<string | null>();
  protected readonly copy = es.calendar;
  protected readonly written = signal('');
  protected readonly suggestions = computed(() => daysWritten(this.written(), this.today(), this.gone() ? -1 : 1).map((day) => ({
    day, label: dayTitle(day), free: this.taken()?.has(day) === false,
  })));

  protected write(event: Event): void {
    this.written.set((event.target as HTMLInputElement).value);
  }

  protected chooseFirst(event: Event): void {
    event.preventDefault();
    const first = this.suggestions()[0];
    if (first) this.chosen.emit(first.day);
  }
}
