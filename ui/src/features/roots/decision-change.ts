import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { KiButton, KiIcon, KiTextarea } from '@kimen/angular';
import { es } from '../../copy/es';
import type { CloseDecision, CloseProposal } from '../../engine/bindings';
import { closeDiff, restoreLineEndings } from '../../rules/close-proposal';

/** One change proposed for a place that still tells a replaced version: the sentence and what it becomes. */
@Component({
  selector: 'vv-decision-change',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiTextarea],
  templateUrl: './decision-change.html',
  styleUrl: './decision-change.css',
  host: { '(keydown.escape)': 'cancel($event)' },
})
export class DecisionChange {
  readonly proposal = input.required<CloseProposal>();
  readonly busy = input(false);
  readonly decision = output<CloseDecision>();
  protected readonly copy = es.cycleClose;
  protected readonly changes = computed(() => closeDiff(this.proposal().quote, this.proposal().edited ?? this.proposal().replacement));
  protected readonly form = signal<{ kind: 'accept' | 'reject'; text: string } | null>(null);

  protected edit(): void {
    this.form.set({ kind: 'accept', text: this.proposal().replacement });
  }

  protected choose(kind: 'accept' | 'reject'): void {
    const form = this.form();
    if (kind === 'accept') {
      this.decision.emit({ kind, edited: form?.kind === 'accept' ? form.text : null });
    } else if (form?.kind === 'reject') {
      this.decision.emit({ kind, reason: form.text });
    } else {
      this.form.set({ kind, text: '' });
    }
  }

  protected setText(value: string): void {
    this.form.update((form) => form && { ...form, text: form.kind === 'accept' ? restoreLineEndings(form.text, value) : value });
  }

  protected cancel(event: Event): void {
    if (!this.form()) return;
    event.stopPropagation();
    this.form.set(null);
  }
}
