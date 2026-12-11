import { ChangeDetectionStrategy, Component, computed, inject, input, signal } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { ChatProposal } from '../../engine/bindings';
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
  imports: [KiButton, KiIcon],
  templateUrl: './proposal.html',
  styleUrl: './proposal.css',
})
export class ChatProposalCard {
  protected readonly chat = inject(ChatStore);
  protected readonly copy = es.chat;
  readonly proposal = input<ChatProposal>();
  readonly prose = input<ChatProseCard>();
  readonly branchLabel = input('');
  protected readonly heading = computed(() => {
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

  protected reject(): void {
    const proposal = this.proposal();
    const prose = this.prose();
    if (proposal) void this.chat.decide(proposal, { kind: 'reject' });
    else if (prose) void this.chat.decideProse(prose, null);
  }
}
