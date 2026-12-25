import { ChangeDetectionStrategy, Component, computed, input, linkedSignal, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import type { Delivery } from '../../engine/bindings';
import { daysWritten, dayTitle } from '../../rules/deliveries';

/** «Cuándo»: the day the part has, and the ways to change it — a press on the calendar, or the day written. */
@Component({
  selector: 'vv-delivery-when',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  templateUrl: './delivery-when.html',
  styleUrl: './delivery-when.css',
})
export class DeliveryWhen {
  readonly part = input.required<Delivery>();
  readonly today = input.required<string>();
  readonly moving = input(false);
  /** What to do while moving, agreeing with what is moved. */
  readonly hint = input.required<string>();
  /** The days that already hold a part, to say which of the ones suggested are free. */
  readonly taken = input.required<ReadonlySet<string>>();
  readonly moved = output<string | null>();
  readonly toggled = output<boolean>();
  protected readonly copy = es.calendar;
  protected readonly written = linkedSignal({ source: () => `${this.part().branchId} ${this.moving()}`, computation: () => '' });
  protected readonly out = computed(() => this.part().status === 'published');
  protected readonly dayLabel = computed(() => {
    const date = this.part().date;
    return date ? dayTitle(date) : this.copy.none;
  });
  protected readonly moveLabel = computed(() => (this.moving() ? this.copy.cancel : this.part().date ? this.copy.change : this.copy.give));
  protected readonly undating = computed(() => this.written() !== '' && this.part().date !== null);
  protected readonly suggestions = computed(() => daysWritten(this.written(), this.today()).map((day) => ({
    day, label: dayTitle(day), free: !this.taken().has(day),
  })));

  protected write(event: Event): void {
    this.written.set((event.target as HTMLInputElement).value);
  }

  protected chooseFirst(event: Event): void {
    event.preventDefault();
    const first = this.suggestions()[0];
    if (first) this.moved.emit(first.day);
  }
}
