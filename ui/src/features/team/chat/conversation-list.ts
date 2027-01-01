import { ChangeDetectionStrategy, Component, computed, ElementRef, inject, output, viewChild } from '@angular/core';
import { KiButton, KiIcon, KiIconButton } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import { ChatStore } from '../../../state/team/chat.store';
import { SearchStore } from '../../../state/search/search.store';
import { ConversationsStore } from '../../../state/team/conversations.store';
import { ConversationRow } from './conversation-row';

/** The work's conversations beside the chat of the whole window: searched by name and by what was said, and kept apart by when (ChatVentana). */
@Component({
  selector: 'vv-conversation-list',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, ConversationRow, KiIcon, KiIconButton],
  templateUrl: './conversation-list.html',
  styleUrl: './conversation-list.css',
  host: { role: 'navigation', '[attr.aria-label]': 'copy.conversations' },
})
export class ConversationList {
  readonly folded = output();
  /** A conversation was chosen, or a new one. */
  readonly chosen = output<string | null>();
  protected readonly chat = inject(ChatStore);
  protected readonly conversations = inject(ConversationsStore);
  protected readonly copy = es.chat.whole;
  protected readonly newTitle = es.chat.newTitle;
  protected readonly search = inject(SearchStore);
  protected readonly everywhere = es.search.heading;
  protected readonly nothing = computed(() => (this.conversations.missing() ? fill(this.copy.none, { words: this.conversations.missing() }) : null));
  private readonly field = viewChild.required<ElementRef<HTMLInputElement>>('field');

  /** Escape empties the search before it does anything else. */
  protected clear(event: Event): void {
    if (this.conversations.query() === '') return;
    event.preventDefault();
    event.stopPropagation();
    this.conversations.query.set('');
  }

  focus(): void {
    this.field().nativeElement.focus();
  }
}
