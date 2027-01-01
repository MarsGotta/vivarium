import { es } from '../../../copy/es';
import type { HeldPlace } from '../../../state/library/held-forms';
import type { ChatStore } from '../../../state/team/chat.store';
import type { OpenWorkStore } from '../../../state/tree/open-work.store';

/** Where the words she types over a proposal of the chat are kept from: how closing the app names them, and the way back. */
export function heldInChat(openWork: OpenWorkStore, chat: ChatStore): () => HeldPlace {
  return () => {
    const work = openWork.id();
    return { name: es.unsaved.where.proposal, show: () => work && chat.showPanel(work) };
  };
}
