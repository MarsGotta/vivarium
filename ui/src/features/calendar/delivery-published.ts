import { ChangeDetectionStrategy, Component, computed, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { Gender } from '../../engine/bindings';
import { dayShort } from '../../rules/deliveries';

/** «¿Dónde la has publicado?»: the link, when she wants to keep it, and the word that it is out. */
@Component({
  selector: 'vv-delivery-published',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    <b class="ask">{{ where() }}</b>
    <input #link class="field" type="url" [attr.aria-label]="where()" [placeholder]="copy.link" (keydown.enter)="published.emit(link.value)" />
    <p class="vv-meta">{{ onDay() }}</p>
    <div class="ways">
      <ki-button variant="secondary" size="sm" [disabled]="busy()" (click)="published.emit(link.value)">{{ publish() }}</ki-button>
      <ki-button variant="quaternary" size="sm" (click)="cancelled.emit()">{{ copy.cancel }}</ki-button>
    </div>
  `,
  styles: `
    :host { display: flex; flex-direction: column; gap: 8px; padding-top: 16px; border-top: 1px solid var(--vv-line); }
    p { margin: 0; }
    .ask { font-size: 15px; font-weight: 600; }
    .field { width: 100%; min-height: 30px; box-sizing: border-box; padding: 0 10px; border: 1px solid var(--vv-line-2); border-radius: 8px; background: var(--vv-raised); font: inherit; color: inherit; }
    .field:focus-visible { outline: 2px solid var(--vv-moss); outline-offset: 1px; }
    .ways { display: flex; gap: 6px; }
  `,
})
export class DeliveryPublished {
  readonly gender = input.required<Gender>();
  readonly today = input.required<string>();
  readonly busy = input(false);
  readonly published = output<string>();
  readonly cancelled = output<void>();
  protected readonly copy = es.calendar;
  protected readonly where = computed(() => (this.gender() === 'masculine' ? this.copy.whereMasculine : this.copy.where));
  protected readonly publish = computed(() => (this.gender() === 'masculine' ? this.copy.publishMasculine : this.copy.publish));
  protected readonly onDay = computed(() => fill(this.copy.onDay, { day: dayShort(this.today()) }));
}
