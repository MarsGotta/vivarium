// The one search session of the app, told which tree she is in and how a result's place is opened.
import { useRef, type ReactNode } from 'react';
import type { Conversation } from '@engine/bindings';

import { rootChatPart } from '../model/entries';
import { SearchSession, type SearchPorts } from '../model/search';
import { openResult } from '../search/open';
import { SearchContext } from './search-context';
import { useSpace } from './space-context';
import { useWork } from './use-work';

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

export function SearchProvider({ children }: { children: ReactNode }) {
  const held = useRef<SearchSession | null>(null);
  const session = (held.current ??= new SearchSession());
  const { space, work, view } = useWork();
  const { reading } = useSpace();
  if (space && work) {
    session.use(work.id, space as unknown as SearchPorts);
    const partOfConversation = (id: string): string | null => {
      const stored = storedIn(space as unknown as Stored, work.id, id);
      const asked = [...(stored?.turns ?? [])].reverse().find((turn) => turn.branch)?.branch?.id;
      const known = view?.nodes.some((node) => node.id === asked && !node.container);
      return (known ? asked : null) ?? rootChatPart(reading?.resumes[work.id]) ?? view?.nodes.find((node) => !node.container)?.id ?? null;
    };
    session.opener = (result) => openResult(result, { work: work.id, view, partOfConversation });
  }
  return <SearchContext.Provider value={session}>{children}</SearchContext.Provider>;
}
