// Whether the chat still has a conversation a note was kept from: the Mac is asked, and without it, what the space holds.
import { useEffect, useState } from 'react';
import type { Conversation } from '@engine/bindings';

import { callText } from '../../team/ai';
import { useAi } from '../../team/ai-context';
import { useSpace } from '../../../space/space-context';
import { storedIn } from '../../../space/stored-talk';

/** The conversation, or null while it is not known to be there. */
export function useTalkThere(work: string, id: string | null): Conversation | null {
  const { client } = useAi();
  const { space } = useSpace();
  const [found, setFound] = useState<Conversation | null>(null);
  useEffect(() => {
    setFound(null);
    if (!id) return undefined;
    let there = true;
    const look = async () => {
      const answer = await client?.ask(callText({ type: 'conversations', workId: work }), false);
      const told = answer?.kind === 'reply' && answer.reply.type === 'conversations' ? answer.reply.items.find((item) => item.id === id) : null;
      // Away from the Mac, a space brought whole from it may still hold the file.
      const kept = told ?? (answer?.kind === 'reply' || !space ? null : storedIn(space, work, id));
      if (there) setFound(kept ?? null);
    };
    void look().catch(() => undefined);
    return () => {
      there = false;
    };
  }, [client, space, work, id]);
  return found;
}
