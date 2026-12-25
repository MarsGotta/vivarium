import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiButton, KiIcon, KiTextarea } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { CloseDecision, CloseProposal } from '../../engine/bindings';
import { closeDiff } from '../../rules/close-proposal';
import { closeForm, withText } from '../../state/close-form';
import { WorkStore } from '../../state/work.store';
import { CloseUndo } from './close-undo';
import { Waits } from '../../shared/waits';

@Component({
  selector: 'vv-close-proposal',
  imports: [KiButton, KiIcon, KiTextarea, CloseUndo, Waits],
  changeDetection: ChangeDetectionStrategy.OnPush,
  templateUrl: './close-proposal.html',
  styleUrl: './close-proposal.css',
  host: { '(keydown.escape)': 'cancel($event)' },
})
export class CloseProposalCard {
  readonly proposal = input.required<CloseProposal>();
  readonly busy = input(false);
  readonly decision = output<CloseDecision>();
  /** Why the last decision on it could not be done. */
  readonly issue = input<string | null>(null);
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
  /** What Vivarium says of a change to a root, below it. */
  protected readonly remark = computed(() => {
    const { kind, quote, note } = this.proposal();
    return kind === 'root' && quote ? note : null;
  });
  /** Whether she can change the words before accepting: not those of the voice, nor a remark with no text of its own. */
  protected readonly editable = computed(() => {
    const { voice, quote, note } = this.proposal();
    return !voice && (!!quote || !note);
  });
  protected readonly voiceQuote = computed(() => fill(this.copy.voiceQuote, { quote: this.proposal().quote }));
  private readonly work = inject(WorkStore);
  protected readonly form = closeForm(this.proposal, () => {
    const [work, branch] = [this.work.work()?.id, this.work.current()?.id];
    return { name: es.unsaved.where.close, show: () => work && branch && this.work.openRequested(work, { close: branch }) };
  });
  protected readonly detail = computed(() => {
    const { rootType, section } = this.proposal();
    return [rootType, section].filter(Boolean).join(es.titleBar.crumbSeparator);
  });

  protected edit(): void {
    this.form.begin({ kind: 'accept', text: this.proposal().replacement });
  }

  protected choose(kind: 'accept' | 'reject'): void {
    const form = this.form();
    if (kind === 'accept') {
      this.decision.emit({ kind, edited: form?.kind === 'accept' ? form.text : null });
    } else if (form?.kind === 'reject') {
      this.decision.emit({ kind, reason: form.text });
    } else {
      this.form.begin({ kind, text: '' });
    }
  }

  protected setText(value: string): void {
    const form = this.form();
    if (form) this.form.set(withText(form, value));
  }

  protected cancel(event: Event): void {
    if (!this.form()) return;
    event.stopPropagation();
    this.form.drop();
  }
}
