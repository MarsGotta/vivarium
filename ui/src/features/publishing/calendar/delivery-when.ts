import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { Delivery } from '../../../engine/bindings';
import { dayTitle } from '../../../rules/publishing/deliveries';
import { DayField } from './day-field';

/** «Cuándo»: the day the part has, and the ways to change it — a press on the calendar, or the day written. */
@Component({
  selector: 'vv-delivery-when',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DayField, KiButton],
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
  protected readonly out = computed(() => this.part().status === 'published');
  protected readonly dayLabel = computed(() => {
    const date = this.part().date;
    return date ? dayTitle(date) : this.copy.none;
  });
  protected readonly moveLabel = computed(() => (this.moving() ? this.copy.cancel : this.part().date ? this.copy.change : this.copy.give));
}
