import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { Delivery, Gender } from '../../engine/bindings';
import type { DayCell, MonthGrid } from '../../rules/calendar';
import { dayOfPart, dayTitle, fillOf, partsOn, standingWord } from '../../rules/deliveries';
import { Tip } from '../../shared/tip';

/** How many parts a day of the month shows before it counts the rest. */
const SHOWN = 3;
const STEPS: Readonly<Record<string, number>> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };

/** A month of Entregas: its days, the parts on them, and the dragging of one to another day. */
@Component({
  selector: 'vv-delivery-month',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, Tip],
  templateUrl: './delivery-month.html',
  styleUrl: './delivery-month.css',
})
export class DeliveryMonth {
  readonly month = input.required<MonthGrid>();
  readonly parts = input.required<readonly Delivery[]>();
  readonly today = input.required<string>();
  readonly gender = input.required<Gender>();
  readonly chosenDay = input<string | null>(null);
  readonly chosenPart = input<string | null>(null);
  readonly moving = input(false);
  readonly summaries = input.required<ReadonlyMap<string, string>>();
  readonly picked = output<Delivery>();
  readonly went = output<string>();
  readonly dayPicked = output<string>();
  readonly dropped = output<{ partId: string; date: string }>();
  protected readonly copy = es.calendar;
  protected readonly fillOf = fillOf;
  private dragged: string | null = null;

  protected shown(day: DayCell): Delivery[] {
    const on = partsOn(this.parts(), day.date);
    return on.length > SHOWN ? on.slice(0, SHOWN - 1) : on;
  }

  protected rest(day: DayCell): number {
    return partsOn(this.parts(), day.date).length - this.shown(day).length;
  }

  protected moreLabel(count: number): string {
    return fill(this.copy.more, { count: String(count) });
  }

  protected dayLabel(day: DayCell): string {
    const title = dayTitle(day.date);
    const count = partsOn(this.parts(), day.date).length;
    if (count === 0) return fill(this.copy.dayFree, { day: title });
    return fill(count === 1 ? this.copy.dayOne : this.copy.dayMany, { day: title, count: String(count) });
  }

  protected tip(part: Delivery): { title: string; body: string; foot: string } {
    const state = standingWord(part, this.gender());
    const foot = part.written ? fill(this.copy.minutesShort, { state, minutes: String(part.minutes) }) : state;
    return { title: part.short, body: this.summaries().get(part.branchId) ?? '', foot };
  }

  /** The arrows walk the days, for who moves a part with the keyboard. */
  protected walk(event: KeyboardEvent): void {
    const from = (event.target as HTMLElement).closest<HTMLElement>('[data-date]');
    const step = STEPS[event.key];
    if (!from || !step) return;
    const days = [...(event.currentTarget as HTMLElement).querySelectorAll<HTMLElement>('[data-date]')];
    const next = days[days.indexOf(from) + step];
    if (!next) return;
    event.preventDefault();
    next.querySelector('button')?.focus();
  }

  protected grab(event: DragEvent, part: Delivery): void {
    this.dragged = part.branchId;
    event.dataTransfer?.setData('text/plain', part.short);
  }

  protected over(event: DragEvent, date: string): void {
    if (this.dragged && date >= this.today()) event.preventDefault();
  }

  protected drop(event: DragEvent, date: string): void {
    event.preventDefault();
    const part = this.parts().find((candidate) => candidate.branchId === this.dragged);
    this.dragged = null;
    if (part && date >= this.today() && dayOfPart(part) !== date) this.dropped.emit({ partId: part.branchId, date });
  }
}
