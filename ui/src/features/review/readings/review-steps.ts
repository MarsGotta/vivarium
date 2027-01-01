import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton } from '@kimen/angular';
import { es } from '../../../copy/es';
import { type Slip, stepTitle, whyLine } from '../../../rules/language/norm';
import { Waits } from '../../../shared/waits';
import { NormStore, type NormStep } from '../../../state/language/norm.store';

const slipOf = (step: NormStep): Slip => (step.kind === 'norm' ? step : { kind: 'spelling', word: step.target.word, correction: step.correction });

/** «Uno a uno» (EstadosRevision): what she is on, in its sentence, why it is one, and what to do with it. Esc ends it. */
@Component({
  selector: 'vv-review-steps',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, Waits],
  template: `
    @if (step(); as current) {
      <h3 class="vv-review-h" role="status">{{ title() }}</h3>
      <p class="passage">
        @for (piece of current.passage; track $index) {
          <span [class.vv-del]="piece.kind === 'del'" [class.vv-add]="piece.kind === 'add'">{{ piece.text }}</span>
        }
      </p>
      <p class="vv-meta why">{{ why() }}</p>
      <div class="actions">
        <ki-button variant="primary" size="sm" [disabled]="!norm.canFix()" [waits]="norm.fixing()" (click)="norm.fixCurrent()">{{ copy.fixOne }}</ki-button>
        <ki-button variant="quaternary" size="sm" [waits]="norm.fixing()" (click)="norm.leave()">{{ copy.leave }}</ki-button>
        @if (norm.plain().length) {
          <ki-button class="rest" variant="quaternary" size="sm" [waits]="norm.fixing()" (click)="norm.fixAll()">{{ copy.fixRest }}</ki-button>
        }
      </div>
    }
  `,
  styles: `
    :host { display: block; }
    .passage { margin: 0 0 10px; font-family: var(--vv-font-prose); font-size: 15px; line-height: 24px; overflow-wrap: anywhere; }
    .why { margin: 0 0 12px; }
    .actions { display: flex; flex-wrap: wrap; gap: 6px; }
    .rest { margin-left: auto; }
  `,
  host: { '(document:keydown.escape)': 'norm.endSteps()' },
})
export class ReviewSteps {
  protected readonly copy = es.norm;
  protected readonly norm = inject(NormStore);
  private readonly slips = computed(() => this.norm.steps().map(slipOf));
  protected readonly step = computed(() => this.norm.steps()[this.norm.at() ?? -1] ?? null);
  protected readonly title = computed(() => stepTitle(this.slips(), this.norm.at() ?? 0));
  protected readonly why = computed(() => {
    const step = this.step();
    return step ? whyLine(slipOf(step)) : '';
  });
}
