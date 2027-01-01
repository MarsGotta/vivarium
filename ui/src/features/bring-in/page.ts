import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiAlert, KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { MigrationStore } from '../../state/bring-in/migration.store';
import { ApplyingStep } from './applying-step';
import { InventoryStep } from './inventory-step';
import { PlanStep } from './plan-step';
import { ReportStep } from './report-step';
import { BringInSteps } from './steps';
import { StoppedCard } from './stopped-card';

const STEP = { choose: 0, space: 0, inventory: 1, plan: 2, proposal: 3, applying: 4, interrupted: 4, report: 4 } as const;

/** The page of every step but the proposal: the steps, a notice when the conversion cannot go on, and the step itself. */
@Component({
  selector: 'vv-bring-in-page',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ApplyingStep, BringInSteps, InventoryStep, KiAlert, KiButton, PlanStep, ReportStep, StoppedCard],
  templateUrl: './page.html',
  styleUrl: './page.css',
  host: { class: 'page' },
})
export class BringInPage {
  protected readonly store = inject(MigrationStore);
  protected readonly copy = es.bringIn;
  protected readonly step = computed(() => STEP[this.store.screen()]);
  private readonly problemText = computed(() => {
    const problem = this.store.problem() ?? this.store.view()?.problem ?? null;
    return problem ? this.copy.problems[problem] : null;
  });
  /** The problem that stops the conversion, or else what the store says outside the proposal, which says it in its own footer. */
  protected readonly alert = computed(() => {
    const problem = this.problemText();
    if (problem) return { heading: this.copy.problemHeading, text: problem };
    const notice = this.step() === 3 ? null : this.store.notice();
    return notice ? { heading: '', text: notice } : null;
  });
}
