import { ChangeDetectionStrategy, Component, computed, input, output, signal } from '@angular/core';
import { KiButton, KiIcon, KiTextarea } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CloseDecision, CloseProposal } from '../../engine/bindings';
import { closeDiff, restoreLineEndings } from '../../rules/close-proposal';
import { CloseUndo } from './close-undo';

@Component({
  selector: 'vv-close-proposal',
  imports: [KiButton, KiIcon, KiTextarea, CloseUndo],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './close-proposal.html',
  styleUrl: './close-proposal.css',
  host: { '(keydown.escape)': 'cancel($event)' },
})
export class CloseProposalCard {
  readonly proposal = input.required<CloseProposal>();
  readonly busy = input(false);
  readonly decision = output<CloseDecision>();
  /** Accepted in this session, so that the acceptance can still be taken back. */
  readonly undoable = input(false);
  readonly undone = output();

  protected readonly copy = es.cycleClose;
  protected readonly replacement = computed(() => this.proposal().edited ?? this.proposal().replacement);
  protected readonly changes = computed(() => closeDiff(this.proposal().quote, this.replacement()));
  protected readonly markdown = computed(() => fill(this.copy.markdown, {
    before: JSON.stringify(this.proposal().quote), after: JSON.stringify(this.replacement()),
  }));
  protected readonly preserveWhitespace = computed(() =>
    [this.proposal().quote, this.replacement()].some((text) => /^\s|\s$|\s{2,}|[\t\r\n]/.test(text)));
  protected readonly newParagraph = computed(() => {
    const { lead, removed, added } = this.changes();
    return lead && !/\s$/.test(lead) && !removed && /^\n\n\S/.test(added) ? added.slice(2) : null;
  });
  protected readonly voiceQuote = computed(() => fill(this.copy.voiceQuote, { quote: this.proposal().quote }));
  protected readonly form = signal<{ kind: 'accept' | 'reject'; text: string } | null>(null);
  protected readonly detail = computed(() => {
    const { rootType, section } = this.proposal();
    return [rootType, section].filter(Boolean).join(es.titleBar.crumbSeparator);
  });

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
    this.form.update((form) => form && {
      ...form, text: form.kind === 'accept' ? restoreLineEndings(form.text, value) : value,
    });
  }

  protected cancel(event: Event): void {
    if (!this.form()) return;
    event.stopPropagation();
    this.form.set(null);
  }
}
