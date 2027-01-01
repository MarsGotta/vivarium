import { afterNextRender, ChangeDetectionStrategy, Component, computed, ElementRef, inject, Injector, input } from '@angular/core';
import { KiButton, KiIcon } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { proposedCopy } from '../../../copy/proposed';
import type { ChangeCard, ChangeItem } from '../../../engine/bindings';
import { changeWords, editable, ofRoots } from '../../../rules/team/proposed-change';
import { ChatStore } from '../../../state/team/chat.store';
import { heldForm } from '../../../state/library/held-forms';
import { OpenWorkStore } from '../../../state/tree/open-work.store';
import { heldInChat } from './held-place';

/** A card of changes the app itself would make: one line each, and nothing is done until she accepts it. */
@Component({
  selector: 'vv-chat-changes',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon],
  templateUrl: './changes.html',
  styleUrls: ['./proposal.css', './changes.css'],
})
export class ChatChangesCard {
  protected readonly chat = inject(ChatStore);
  protected readonly copy = es.chat;
  protected readonly own = proposedCopy;
  readonly card = input.required<ChangeCard>();
  protected readonly lines = computed(() => this.card().items.map((item, index) => {
    const { line, details, was } = changeWords(item);
    return {
      item,
      index,
      line,
      /** Under the line: what a new root says, and what the change replaces while it waits for her. */
      under: was && item.status === 'open' ? [...details, was] : details,
      text: editable(item.change),
      number: fill(proposedCopy.text, { number: String(index + 1) }),
    };
  }));
  protected readonly many = computed(() => this.card().items.length > 1);
  protected readonly heading = computed(() => this.many()
    ? fill(proposedCopy.headingMany, { count: String(this.card().items.length) })
    : proposedCopy.heading);
  protected readonly open = computed(() => this.card().items.some((item) => item.status === 'open'));
  private readonly accepted = computed(() => this.card().items.some((item) => item.status === 'accepted'));
  private readonly onlyRoots = computed(() => this.card().items.every((item) => item.status !== 'accepted' || ofRoots(item.change)));
  protected readonly decidedLine = computed(() => {
    if (!this.accepted()) return this.copy.rejectedNothing;
    return this.onlyRoots() ? this.copy.appliedRoot : this.copy.accepted;
  });
  protected readonly decidedIcon = computed(() => this.accepted() ? 'check' : 'x');
  protected readonly took = this.accepted;
  protected readonly hasText = (one: { text: string | null }): boolean => one.text !== null;
  protected readonly undoable = computed(() => !this.open() && this.chat.undoable().has(this.card().id));
  /** Her own words for each change, while she edits; null when she is not. They wait for her as those of any form. */
  protected readonly edited = heldForm<readonly (string | null)[] | null>(
    () => `changes/${this.card().id}`, heldInChat(inject(OpenWorkStore), this.chat), null);
  protected readonly editing = computed(() => this.open() && this.edited() !== null);
  private readonly root = inject<ElementRef<HTMLElement>>(ElementRef);
  private readonly injector = inject(Injector);

  protected blocked(item: ChangeItem): string | null {
    return item.status === 'open' && item.blocked ? proposedCopy.blocked[item.blocked] : null;
  }

  /** The button she pressed became the fields: the keyboard goes on in the first. */
  protected edit(): void {
    this.edited.begin(this.card().items.map((item) => editable(item.change)));
    afterNextRender(() => this.root.nativeElement.querySelector('textarea')?.focus(), { injector: this.injector });
  }

  protected write(index: number, text: string): void {
    this.edited.set(this.edited()?.map((one, at) => at === index ? text : one) ?? null);
  }

  protected async accept(): Promise<void> {
    const card = this.card();
    const words = this.edited() ?? card.items.map(() => null);
    if (await this.chat.decideCard(card, { kind: 'apply', shown: card, words: [...words] })) this.edited.drop();
  }

  protected reject(): void {
    void this.chat.decideCard(this.card(), { kind: 'reject', reason: null });
  }
}
