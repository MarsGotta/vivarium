import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import type { OrderWords } from '../../../rules/publishing/deliveries';
import { Side } from '../../../shared/side';
import { OneStop } from '../../../shared/one-stop';

/** A new day would change the order of publication: whether that part alone moves, or the ones behind it too. */
@Component({
  selector: 'vv-delivery-question',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, OneStop, Side],
  template: `
<vv-side [heading]="question().title" (closed)="closed.emit()">
  <div>
    <p class="soft">{{ question().behind }}</p>
    <div class="choices" role="radiogroup" vvOneStop [attr.aria-label]="question().title">
      @for (answer of answers(); track answer.all) {
        <button type="button" class="vv-plain vv-ar-r" role="radio" [attr.aria-checked]="all() === answer.all"
          [attr.data-on]="all() === answer.all ? '' : null" (click)="all.set(answer.all)"><i></i><span>{{ answer.label }}<small>{{ answer.body }}</small></span></button>
      }
    </div>
    <div class="ways">
      <ki-button variant="secondary" size="sm" (click)="answered.emit(all())">{{ copy.move }}</ki-button>
      <ki-button variant="quaternary" size="sm" (click)="closed.emit()">{{ copy.cancel }}</ki-button>
    </div>
  </div>
</vv-side>
  `,
  styles: `
    :host { display: contents; }
    .soft { color: var(--vv-ink-2); }
    .choices { margin: 12px 0; }
    .choices button { width: 100%; padding: 6px 0; }
    .ways { display: flex; gap: 6px; }
  `,
})
export class DeliveryQuestion {
  readonly question = input.required<OrderWords>();
  readonly closed = output<void>();
  /** Whether the ones behind move too. */
  readonly answered = output<boolean>();
  protected readonly copy = es.calendar;
  protected readonly all = signal(false);
  protected readonly answers = computed(() => {
    const { only, onlyBody, all, allBody } = this.question();
    return [{ all: false, label: only, body: onlyBody }, { all: true, label: all, body: allBody }];
  });
}
