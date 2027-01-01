import { ChangeDetectionStrategy, Component, TemplateRef, ViewContainerRef, inject, input, output, signal, viewChild } from '@angular/core';
import { KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { Delivery, Gender } from '../../../engine/bindings';
import type { DayCell, MonthGrid } from '../../../rules/publishing/calendar';
import { dayOfPart, dayTitle, fillOf, partsOn, standingWord } from '../../../rules/publishing/deliveries';
import { Tip } from '../../../shared/tip';

/** How many parts a day of the month shows before it counts the rest. */
const SHOWN = 3;
/** The room around what is carried, for its shadow and its turn (delivery-month.css). */
const ROOM = 32;
const STEPS: Readonly<Record<string, number>> = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 };

/** A month of Entregas: its days, the parts on them, and the dragging of one to another day. */
@Component({
  selector: 'vv-delivery-month',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, Tip],
  templateUrl: './delivery-month.html',
  styleUrl: './delivery-month.css',
  host: { '(document:dragover)': 'over($event)' },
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
  /** The part she drags, and the day it is over while it can be left there (EntregasEstados, «Arrastrar a otro día»). */
  protected readonly dragged = signal<string | null>(null);
  protected readonly under = signal<string | null>(null);
  private readonly carried = viewChild.required<TemplateRef<{ $implicit: Delivery; width: number }>>('carried');
  private readonly views = inject(ViewContainerRef);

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
    this.dragged.set(part.branchId);
    event.dataTransfer?.setData('text/plain', part.short);
    const box = (event.currentTarget as HTMLElement).getBoundingClientRect();
    const view = this.views.createEmbeddedView(this.carried(), { $implicit: part, width: box.width });
    view.detectChanges();
    event.dataTransfer?.setDragImage(view.rootNodes[0] as Element, event.clientX - box.left + ROOM, event.clientY - box.top + ROOM);
    // The web view takes its picture as this ends, and the page is not drawn with it.
    requestAnimationFrame(() => view.destroy());
  }

  /** Wherever the pointer goes with it: a day still to come takes it, and nothing else does. */
  protected over(event: DragEvent): void {
    if (this.dragged() === null) return;
    const date = (event.target as Element).closest<HTMLElement>('[data-date]')?.dataset['date'] ?? '';
    const takes = date >= this.today();
    this.under.set(takes ? date : null);
    if (takes) event.preventDefault();
  }

  protected drop(event: DragEvent, date: string): void {
    event.preventDefault();
    const part = this.parts().find((candidate) => candidate.branchId === this.dragged());
    this.release();
    if (part && date >= this.today() && dayOfPart(part) !== date) this.dropped.emit({ partId: part.branchId, date });
  }

  protected release(): void {
    this.dragged.set(null);
    this.under.set(null);
  }
}
