import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiIcon, KiLink, KiNote } from '@kimen/angular';
import { es, fill } from '../../../copy/es';
import type { ChatPlace, ChatTurn } from '../../../engine/bindings';
import { citationsOf, firstWords } from '../../../rules/team/chat-places';
import { ChatPlacesStore } from '../../../state/team/chat-places.store';

/**
 * Under an answer that has ended: where it takes her, where each quote of hers is, and the words it quotes that
 * Vivarium does not find in the work, so that an invented quote does not pass for hers.
 */
@Component({
  selector: 'vv-chat-places',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiIcon, KiLink, KiNote],
  templateUrl: './places.html',
  styleUrl: './places.css',
  host: { '[hidden]': 'empty()' },
})
export class ChatAnswerPlaces {
  readonly turn = input.required<ChatTurn>();
  private readonly places = inject(ChatPlacesStore);
  protected readonly copy = es.chat.places;
  protected readonly quotes = computed(() => citationsOf(this.turn().citations ?? []));
  protected readonly notice = computed(() => {
    const notice = this.places.notice();
    return notice?.turnId === this.turn().id ? notice.text : null;
  });
  /** Nothing is said while the answer is being written. */
  protected readonly empty = computed(() => this.turn().stage === 'thinking'
    || (!this.turn().opens && !this.quotes().found.length && !this.quotes().missing.length));
  protected readonly words = firstWords;

  protected label(place: ChatPlace): string {
    return this.places.label(place);
  }

  protected goTo(place: ChatPlace): string {
    return fill(this.copy.goTo, { label: this.label(place) });
  }

  protected open(event: Event, place: ChatPlace): void {
    event.preventDefault();
    this.places.open(this.turn().id, place);
  }
}
