import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton, KiIcon, KiTextarea } from '@kimen/angular';
import { es } from '../../copy/es';
import type { CloseDecision, CloseProposal } from '../../engine/bindings';
import { closeDiff, herWords } from '../../rules/review/close-proposal';
import { closeForm } from '../../state/review/close-form';
import { type PlaceRequest, WorkStore } from '../../state/writing/work.store';
import { OpenWorkStore } from '../../state/tree/open-work.store';
import { Waits } from '../../shared/waits';

/** One change proposed for a place that still tells a replaced version: the sentence and what it becomes. */
@Component({
  selector: 'vv-decision-change',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiTextarea, Waits],
  templateUrl: './decision-change.html',
  styleUrl: './decision-change.css',
  host: { '(keydown.escape)': 'cancel($event)' },
})
export class DecisionChange {
  readonly proposal = input.required<CloseProposal>();
  readonly busy = input(false);
  readonly decision = output<CloseDecision>();
  /** The page the change is on: the decision's root, or its entry of the Cuaderno. */
  readonly page = input.required<PlaceRequest>();
  protected readonly copy = es.cycleClose;
  protected readonly changes = computed(() => closeDiff(this.proposal().quote, this.proposal().edited ?? this.proposal().replacement));
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  protected readonly form = closeForm(this.proposal, () => {
    const [work, page] = [this.openWork.id(), this.page()];
    return { name: es.unsaved.where.decision, show: () => work && this.work.openRequested(work, page) };
  });

  protected edit(): void {
    this.form.begin({ kind: 'accept', text: this.proposal().replacement });
  }

  protected choose(kind: 'accept' | 'reject'): void {
    const form = this.form();
    if (kind === 'accept') {
      this.decision.emit({ kind, edited: form?.kind === 'accept' ? herWords(form.text, this.proposal().replacement) : null });
    } else if (form?.kind === 'reject') {
      this.decision.emit({ kind, reason: form.text });
    } else {
      this.form.begin({ kind, text: '' });
    }
  }

  protected setText(value: string): void {
    const form = this.form();
    if (form) this.form.set({ ...form, text: value });
  }

  protected cancel(event: Event): void {
    if (!this.form()) return;
    event.stopPropagation();
    this.form.drop();
  }
}
