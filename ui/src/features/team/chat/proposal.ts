import { afterNextRender, booleanAttribute, ChangeDetectionStrategy, Component, computed, ElementRef, inject, Injector, input, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiTextarea } from '@kimen/angular';
import { agree, es, fill } from '../../../copy/es';
import type { ChatProposal, ChatTurn } from '../../../engine/bindings';
import { dayOf } from '../../../rules/time';
import { acceptedEntry } from '../../../rules/notebook/plot-decision';
import { type ChatProseCard, ChatStore } from '../../../state/team/chat.store';
import { ChatPlacesStore } from '../../../state/team/chat-places.store';
import { heldForm } from '../../../state/library/held-forms';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { heldInChat } from './held-place';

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
  private readonly openWork = inject(OpenWorkStore);
  protected readonly copy = es.chat;
  readonly proposal = input<ChatProposal>();
  readonly prose = input<ChatProseCard>();
  /** The turn a change to a part belongs to. */
  readonly turn = input<ChatTurn>();
  private readonly branch = computed(() => this.turn()?.branch ?? null);
  /** In the card of focus mode: the change and its two answers, «Aplicar» and «Descartar». */
  readonly brief = input(false, { transform: booleanAttribute });
  /** The whole window, where the part is not beside it: a change to one offers to go and see it there. */
  readonly wide = input(false, { transform: booleanAttribute });
  private readonly places = inject(ChatPlacesStore);
  protected readonly focusCopy = es.focus;
  /** A plot decision: the card shows the whole entry it would add to the notebook, exactly. */
  protected readonly decision = computed(() => this.proposal()?.kind === 'decision');
  protected readonly heading = computed(() => {
    const proposal = this.proposal();
    if (proposal?.kind === 'decision') return fill(this.copy.plotDecision, { title: proposal.label });
    const paragraph = this.prose()?.paragraph;
    const target = this.proposal()?.label || this.partName() || this.copy.outline;
    const words = this.wide() ? this.copy.whole : this.copy;
    return paragraph === null || paragraph === undefined
      ? fill(words.proposal, { target })
      : fill(words.proseProposal, { target, paragraph: String(paragraph) });
  });
  /** The part of the tree the change is for; the window, with no tree beside it, names it with where it is: «8 · Nora (III)». */
  private readonly node = computed(() => this.openWork.work()?.nodes.find((node) => node.id === this.branch()?.id));
  private readonly partName = computed(() => (this.wide() && this.node()?.short) || this.branch()?.label);
  /** «Ver en la parte», in the word of the kit. */
  protected readonly seeIn = computed(() => {
    const level = this.wide() && this.prose() ? this.node()?.level : undefined;
    return level ? fill(agree(this.copy.whole.seeIn, level.gender), { noun: level.noun }) : null;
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
  /** She changed the sentence while the answer was on its way: there is nothing left to accept it on, and the card says so. */
  protected readonly gone = es.comments.stale;
  protected readonly placed = computed(() => !this.prose() || Boolean(this.prose()?.card.ranges.length));
  private readonly heldKey = computed(() => this.proposal()?.id ?? this.prose()?.id ?? '');
  private readonly heldAt = heldInChat(this.openWork, this.chat);
  /** Her own words for the change, while she edits it; null when she is not. */
  protected readonly edited = heldForm<string | null>(() => `proposal/${this.heldKey()}`, this.heldAt, null);
  protected readonly editing = computed(() => this.status() === 'open' && this.edited() !== null);
  /** Her reason, while she is setting the card aside; null when she is not. */
  protected readonly reason = heldForm<string | null>(() => `proposal-reason/${this.heldKey()}`, this.heldAt, null);
  private readonly why = viewChild('why', { read: ElementRef });
  private readonly own = viewChild<ElementRef<HTMLTextAreaElement>>('replacement');
  private readonly injector = inject(Injector);
  /** What a decision card writes if she accepts it today: its text and the line that marks her acceptance. */
  protected readonly entry = computed(() => acceptedEntry(this.replacement(), dayOf(new Date())));
  protected readonly replacement = computed(() => this.pending()?.replacement ?? this.proposal()?.replacement
    ?? this.prose()?.card.comment.proposal ?? '');
  protected readonly markup = computed(() => diff(
    this.proposal()?.quote ?? this.prose()?.card.comment.quote ?? '', this.replacement(),
  ));

  /** Opens the part at the words the change is for, with the conversation beside it. */
  protected see(): void {
    const [branch, turn, prose] = [this.branch(), this.turn(), this.prose()];
    if (branch && turn && prose) this.places.open(turn.id, { kind: 'branch', ...branch, quote: prose.card.comment.quote });
  }

  /** The button she pressed became the field: the keyboard goes on in it. */
  protected edit(): void {
    this.edited.begin(this.replacement());
    afterNextRender(() => this.own()?.nativeElement.focus(), { injector: this.injector });
  }

  protected async accept(): Promise<void> {
    const replacement = this.edited() ?? this.replacement();
    const proposal = this.proposal();
    const prose = this.prose();
    const recorded = proposal
      ? await this.chat.decide(proposal, { kind: 'accept', shown: proposal, replacement })
      : prose && await this.chat.decideProse(prose, replacement);
    if (recorded || this.pending()?.applied) this.edited.drop();
  }

  /**
   * «Rechazar» on a card of the chat asks first for an optional reason, as a close does, and the second «Rechazar»
   * sets it aside. A change to the branch is a comment: its reasons are the comment's own, in the editor.
   */
  protected reject(): void {
    const proposal = this.proposal();
    const prose = this.prose();
    const reason = this.reason();
    if (proposal && reason === null && !this.pending() && !this.brief()) {
      this.reason.begin('');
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
    if (await this.chat.decide(proposal, { kind: 'reject', reason: reason?.trim() || null })) this.reason.drop();
  }
}
