// A conversation as this device's own files hold it, with no Mac to ask.
import type { Conversation } from '@engine/bindings';

/** What reads a conversation from this device's own files. */
export interface Stored {
  storedConversation(workId: string, conversationId: string): string;
}

/** Null when its file cannot be read any more: the chat then says what it knows of it. */
export function storedIn(space: Stored, work: string, id: string): Conversation | null {
  try {
    return JSON.parse(space.storedConversation(work, id)) as Conversation | null;
  } catch {
    return null;
  }
}
