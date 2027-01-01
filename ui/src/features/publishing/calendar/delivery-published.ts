import { ChangeDetectionStrategy, Component, computed, DestroyRef, ElementRef, inject, input, output, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { Gender } from '../../../engine/bindings';
import { dayNear, dayTitle } from '../../../rules/publishing/deliveries';
import { DayField } from './day-field';

/** «¿Dónde la has publicado?»: the link, when she wants to keep it, the day it came out and the word that it is out. */
@Component({
  selector: 'vv-delivery-published',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [DayField, KiButton],
  template: `
    <b class="ask">{{ where() }}</b>
    <input #link class="vv-ar-inp" type="url" [attr.aria-label]="where()" [placeholder]="copy.link" (keydown.enter)="say(link.value)" />
    <p class="vv-meta">{{ onDay() }} · <button type="button" class="vv-plain" [attr.aria-expanded]="changing()" (click)="changing.set(!changing())">{{ copy.change }}</button></p>
    @if (changing()) {
      <vv-day-field [gone]="true" [today]="today()" (chosen)="choose($event)" />
    }
    <div class="ways">
      <ki-button variant="secondary" size="sm" [disabled]="busy()" (click)="say(link.value)">{{ publish() }}</ki-button>
      <ki-button variant="quaternary" size="sm" (click)="cancelled.emit()">{{ copy.cancel }}</ki-button>
    </div>
  `,
  styles: `
    :host { display: flex; flex-direction: column; gap: 8px; padding-top: 16px; scroll-margin-bottom: 16px; border-top: 1px solid var(--vv-line); }
    p { margin: 0; }
    p button:hover { text-decoration: underline; }
    .ask { margin-bottom: 4px; font-size: 15px; font-weight: 600; }
    input { font: inherit; color: inherit; }
    input:focus-visible { outline: 2px solid var(--vv-moss); outline-offset: 1px; }
    .ways { display: flex; gap: 6px; margin-top: 6px; }
  `,
})
export class DeliveryPublished {
  readonly gender = input.required<Gender>();
  readonly today = input.required<string>();
  readonly busy = input(false);
  readonly published = output<{ link: string | null; day: string | null }>();
  readonly cancelled = output<void>();
  protected readonly copy = es.calendar;
  protected readonly where = computed(() => (this.gender() === 'masculine' ? this.copy.whereMasculine : this.copy.where));
  protected readonly publish = computed(() => (this.gender() === 'masculine' ? this.copy.publishMasculine : this.copy.publish));
  /** The day she chose; with none, it is today, whichever day that is when she says it. */
  private readonly picked = signal<string | null>(null);
  private readonly day = computed(() => this.picked() ?? this.today());
  protected readonly changing = signal(false);
  protected readonly onDay = computed(() => {
    const [day, today] = [this.day(), this.today()];
    return day === today ? fill(this.copy.onDay, { day: dayNear(day, today) }) : dayTitle(day);
  });

  constructor() {
    const host = inject<ElementRef<HTMLElement>>(ElementRef).nativeElement;
    // It opens under the steps, which a low window leaves out of sight, and grows with its buttons and with the field of the day.
    const observer = new ResizeObserver(() => host.scrollIntoView({ block: 'nearest' }));
    observer.observe(host);
    inject(DestroyRef).onDestroy(() => observer.disconnect());
  }

  protected choose(day: string | null): void {
    if (day) this.picked.set(day);
    this.changing.set(false);
  }

  protected say(link: string): void {
    this.published.emit({ link: link.trim() || null, day: this.picked() });
  }
}
