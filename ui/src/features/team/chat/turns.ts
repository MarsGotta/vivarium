import { booleanAttribute, ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { KiConversation, KiIcon, KiMarkdown, KiMessage } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { ChatTurn } from '../../../engine/bindings';
import { clockOf } from '../../../rules/time';
import { Thinking } from '../../../shared/thinking';
import { ChatPlacesStore } from '../../../state/team/chat-places.store';
import { ChatStore } from '../../../state/team/chat.store';
import { ChatChangesCard } from './changes';
import { ChatNotice } from './notice';
import { ChatAnswerPlaces } from './places';
import { ChatProposalCard } from './proposal';
import { WritingCaret } from './writing-caret';

/** What has been said in the open conversation, wherever it is read: the panel, or the card of focus mode. */
@Component({
  selector: 'vv-chat-turns',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ChatAnswerPlaces, ChatChangesCard, ChatNotice, ChatProposalCard, KiConversation, KiIcon, KiMarkdown, KiMessage, Thinking, WritingCaret],
  templateUrl: './turns.html',
  styleUrl: './turns.css',
  host: { '[class.brief]': 'brief()', '[class.narrow]': 'narrow()', '[class.wide]': 'wide()' },
})
export class ChatTurns {
  protected readonly chat = inject(ChatStore);
  private readonly places = inject(ChatPlacesStore);
  protected readonly copy = es.chat;
  /** The card of focus mode: the words alone, with no names over them, and a change with its two answers. */
  readonly brief = input(false, { transform: booleanAttribute });
  /** The panel at the width of Main, with no list of conversations beside it. */
  readonly narrow = input(false);
  /** The whole window: the column of ChatVentana, with its own words. */
  readonly wide = input(false, { transform: booleanAttribute });
  /** A notice under the turns sends her to the versions. */
  readonly versions = output<void>();
  /** Who answers, for the words of a reply that does not come. */
  protected readonly agent = computed(() => es.settings.modelNames[this.chat.model()]);

  protected context(turn: ChatTurn): string {
    return fill(turn.stage === 'thinking' ? this.copy.reading : this.wide() ? this.copy.whole.read : this.copy.read, { context: turn.reading.join(' · ') });
  }

  protected limitText(at: number | null): string {
    return at ? fill(this.copy.limitReset, { time: clockOf(at).time }) : this.copy.limitBody;
  }

  /**
   * A link inside an answer never moves the window: an id of the work opens in the app, and nothing else is followed.
   * The link lives in Kimen's shadow tree, so it is read from the event's path.
   */
  protected followLink(event: Event, turnId: string): void {
    const link = event.composedPath().find((target): target is HTMLAnchorElement => target instanceof HTMLAnchorElement);
    if (!link) return;
    event.preventDefault();
    if (event.type === 'click') this.places.openLink(turnId, link.getAttribute('href') ?? '');
  }
}
