import { afterNextRender, ChangeDetectionStrategy, Component, computed, ElementRef, inject, Injector, input, signal, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiTextarea } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { ChatProposal } from '../../engine/bindings';
import { acceptedEntry, stampDay } from '../../rules/plot-decision';
import { type ChatProseCard, ChatStore } from '../../state/chat.store';

function diff(quote: string, replacement: string): { prefix: string; removed: string; added: string; suffix: string } {
  const before = Array.from(quote);
  const after = Array.from(replacement);
  let start = 0;
  let end = 0;
  const length = Math.min(before.length, after.length);
  while (start < length && before[start] === after[start]) start += 1;
  while (end < length - start && before.at(-1 - end) === after.at(-1 - end)) end += 1;
  return {
    prefix: before.slice(0, start).join(''),
    removed: before.slice(start, before.length - end).join(''),
    added: after.slice(start, after.length - end).join(''),
    suffix: before.slice(before.length - end).join(''),
  };
}

@Component({
  selector: 'vv-chat-proposal',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiTextarea],
  templateUrl: './proposal.html',
  styleUrl: './proposal.css',
})
export class ChatProposalCard {
  protected readonly chat = inject(ChatStore);
  protected readonly copy = es.chat;
  readonly proposal = input<ChatProposal>();
  readonly prose = input<ChatProseCard>();
  readonly branchLabel = input('');
  /** A plot decision: the card shows the whole entry it would add to the notebook, exactly. */
  protected readonly decision = computed(() => this.proposal()?.kind === 'decision');
  protected readonly heading = computed(() => {
    const proposal = this.proposal();
    if (proposal?.kind === 'decision') return fill(this.copy.plotDecision, { title: proposal.label });
    const paragraph = this.prose()?.paragraph;
    const target = this.proposal()?.label || this.branchLabel() || this.copy.outline;
    return paragraph === null || paragraph === undefined
      ? fill(this.copy.proposal, { target })
      : fill(this.copy.proseProposal, { target, paragraph: String(paragraph) });
  });
  protected readonly status = computed(() => this.proposal()?.status ?? this.prose()?.card.comment.status);
  /** «Aceptada · la raíz cambió y el mapa se recalculó», «Rechazada · ningún archivo cambió». */
  protected readonly decidedLine = computed(() => {
    if (this.status() !== 'accepted') return this.copy.rejectedNothing;
    if (this.decision()) return this.copy.appliedDecision;
    return this.proposal() ? this.copy.appliedRoot : this.copy.appliedHere;
  });
  /** A proposal accepted in this session can be taken back while the file is as the acceptance left it. */
  protected readonly undoable = computed(() => {
    const id = this.proposal()?.id;
    return this.status() === 'accepted' && id !== undefined && this.chat.undoable().has(id);
  });
  protected readonly pending = computed(() => this.proposal()?.pending);
  protected readonly placed = computed(() => !this.prose() || Boolean(this.prose()?.card.ranges.length));
  protected readonly edited = signal<string | null>(null);
  /** Her reason, while she is setting the card aside; null when she is not. */
  protected readonly reason = signal<string | null>(null);
  private readonly why = viewChild('why', { read: ElementRef });
  private readonly injector = inject(Injector);
  /** What a decision card writes if she accepts it today: its text and the line that marks her acceptance. */
  protected readonly entry = computed(() => acceptedEntry(this.replacement(), stampDay(new Date())));
  protected readonly replacement = computed(() => this.pending()?.replacement ?? this.proposal()?.replacement
    ?? this.prose()?.card.comment.proposal ?? '');
  protected readonly markup = computed(() => diff(
    this.proposal()?.quote ?? this.prose()?.card.comment.quote ?? '', this.edited() ?? this.replacement(),
  ));

  protected async accept(): Promise<void> {
    const replacement = this.edited() ?? this.replacement();
    const proposal = this.proposal();
    const prose = this.prose();
    const recorded = proposal
      ? await this.chat.decide(proposal, { kind: 'accept', shown: proposal, replacement })
      : prose && await this.chat.decideProse(prose, replacement);
    if (recorded || this.pending()?.applied) this.edited.set(null);
  }

  /**
   * «Rechazar» on a card of the chat asks first for an optional reason, as a close does, and the second «Rechazar»
   * sets it aside. A change to the branch is a comment: its reasons are the comment's own, in the editor.
   */
  protected reject(): void {
    const proposal = this.proposal();
    const prose = this.prose();
    const reason = this.reason();
    if (proposal && reason === null && !this.pending()) {
      this.edited.set(null);
      this.reason.set('');
      // The button she pressed became the field: the keyboard goes on in it.
      afterNextRender(() => this.focusReason(), { injector: this.injector });
      return;
    }
    if (proposal) void this.setAside(proposal, reason);
    else if (prose) void this.chat.decideProse(prose, null);
  }

  /** A Kimen field keeps its native textarea in its shadow, once it has rendered: that is what takes the keyboard. */
  private focusReason(): void {
    const field = this.why()?.nativeElement as (HTMLElement & { componentOnReady?: () => Promise<unknown> }) | undefined;
    const ready = field?.componentOnReady?.() ?? Promise.resolve();
    void ready.then(() => (field?.shadowRoot?.querySelector('textarea') ?? field)?.focus());
  }

  /** Her reason stays in its field until the card is set aside: a refused save keeps what she wrote. */
  private async setAside(proposal: ChatProposal, reason: string | null): Promise<void> {
    if (await this.chat.decide(proposal, { kind: 'reject', reason: reason?.trim() || null })) this.reason.set(null);
  }
}
