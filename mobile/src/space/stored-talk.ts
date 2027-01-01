// What a conversation needs that this device can answer by itself, with no Mac to ask: one as its own files hold it, and the
// part one about a root hangs on.
import type { Conversation, Resume } from '@engine/bindings';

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

/** The part a root's question hangs on, as the desktop's chat needs one: the part she last wrote in that work, or none. */
export function rootChatPart(resume: Resume | null | undefined): string | null {
  return resume?.follow?.branchId ?? null;
}
