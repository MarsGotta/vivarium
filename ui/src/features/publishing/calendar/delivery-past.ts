import { ChangeDetectionStrategy, Component, input, output } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';

/** A day that went by changes nothing; pressing the part offers what she may want to say about it. */
@Component({
  selector: 'vv-delivery-past',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton],
  template: `
    <p>{{ line() }}</p>
    <div class="ways">
      <ki-button variant="quaternary" size="xs" [disabled]="busy()" (click)="moved.emit()">{{ today() }}</ki-button>
      <ki-button variant="quaternary" size="xs" [disabled]="busy()" (click)="dropped.emit()">{{ copy.drop }}</ki-button>
      <ki-button variant="quaternary" size="xs" [disabled]="busy()" (click)="already.emit()">{{ out() }}</ki-button>
    </div>
  `,
  styles: `
    :host { display: flex; flex-direction: column; gap: 8px; padding-top: 16px; border-top: 1px solid var(--vv-line); }
    p { margin: 0; }
    .ways { display: flex; flex-wrap: wrap; gap: 4px; margin-left: -8px; }
  `,
})
export class DeliveryPast {
  readonly line = input.required<string>();
  readonly today = input.required<string>();
  readonly out = input.required<string>();
  readonly busy = input(false);
  readonly moved = output<void>();
  readonly dropped = output<void>();
  readonly already = output<void>();
  protected readonly copy = es.calendar;
}
