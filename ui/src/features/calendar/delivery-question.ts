import { ChangeDetectionStrategy, Component, input, output, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { Side } from '../../shared/side';

/** What the question about the order says: the part that moves and the ones behind it. */
export interface OrderWords {
  readonly title: string;
  readonly behind: string;
  readonly only: string;
  readonly onlyBody: string;
  readonly all: string;
  readonly allBody: string;
}

/** A new day would change the order of publication: whether that part alone moves, or the ones behind it too. */
@Component({
  selector: 'vv-delivery-question',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Side],
  template: `
<vv-side [heading]="question().title" (closed)="closed.emit()">
  <p class="soft">{{ question().behind }}</p>
  <fieldset class="choices">
    <label><input type="radio" name="behind" [checked]="!all()" (change)="all.set(false)" /><span><span>{{ question().only }}</span><small>{{ question().onlyBody }}</small></span></label>
    <label><input type="radio" name="behind" [checked]="all()" (change)="all.set(true)" /><span><span>{{ question().all }}</span><small>{{ question().allBody }}</small></span></label>
  </fieldset>
  <div class="ways">
    <ki-button variant="secondary" size="sm" (click)="answered.emit(all())">{{ copy.move }}</ki-button>
    <ki-button variant="quaternary" size="sm" (click)="closed.emit()">{{ copy.cancel }}</ki-button>
  </div>
</vv-side>
  `,
  styles: `
    :host { display: contents; }
    .soft { color: var(--vv-ink-2); }
    .choices { display: flex; flex-direction: column; gap: 10px; margin: 0; padding: 0; border: 0; }
    .choices label { display: flex; gap: 8px; align-items: flex-start; }
    .choices input { appearance: auto; -webkit-appearance: radio; width: 14px; height: 14px; margin: 3px 0 0; flex: none; accent-color: var(--vv-moss); }
    .choices span > span { display: block; }
    .choices small { display: block; color: var(--vv-ink-3); font-size: 12px; line-height: 17px; }
    .ways { display: flex; gap: 6px; }
  `,
})
export class DeliveryQuestion {
  readonly question = input.required<OrderWords>();
  readonly closed = output<void>();
  /** Whether the ones behind move too. */
  readonly answered = output<boolean>();
  protected readonly copy = es.calendar;
  protected readonly all = signal(true);
}
