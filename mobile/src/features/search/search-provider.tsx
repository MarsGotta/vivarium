// The one search session of the app, told which tree she is in and how a result's place is opened.
import { useRef, type ReactNode } from 'react';

import { rootChatPart } from '../../space/stored-talk';
import { SearchSession } from './search-model';
import { openResult } from './open';
import { SearchContext } from './search-context';
import { useSpace } from '../../space/space-context';
import { storedIn } from '../../space/stored-talk';
import { useWork } from '../../space/use-work';

export function SearchProvider({ children }: { children: ReactNode }) {
  const held = useRef<SearchSession | null>(null);
  const session = (held.current ??= new SearchSession());
  const { space, work, view } = useWork();
  const { reading } = useSpace();
  if (space && work) {
    session.use(work.id, space);
    const partOfConversation = (id: string): string | null => {
      const stored = storedIn(space, work.id, id);
      const asked = [...(stored?.turns ?? [])].reverse().find((turn) => turn.branch)?.branch?.id;
      const known = view?.nodes.some((node) => node.id === asked && !node.container);
      return (known ? asked : null) ?? rootChatPart(reading?.resumes[work.id]) ?? view?.nodes.find((node) => !node.container)?.id ?? null;
    };
    session.opener = (result) => openResult(result, { work: work.id, view, partOfConversation });
  }
  return <SearchContext.Provider value={session}>{children}</SearchContext.Provider>;
}
