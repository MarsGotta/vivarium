// The voice proposals the closes left undecided. They wait in the Mac's hidden files, which no sync carries, so the Mac brings them with
// its answer about «Pulir mi voz», and each decision goes back through the close's own `Decide`.
import { useCallback, useEffect, useRef, useState } from 'react';
import type { CloseDecision, VoicePending } from '@engine/bindings';

import { closeCall } from '../review/close-model';
import { newRequestId } from '../team/ai-client';
import { polishCall } from '../team/entries';
import { useAi } from '../team/ai-context';
import { useSync } from '../phone/use-sync';

export interface Proposals {
  readonly items: readonly VoicePending[];
  readonly busy: boolean;
  readonly failed: boolean;
  /** True when the Mac took the decision. */
  readonly decide: (item: VoicePending, choice: CloseDecision) => Promise<boolean>;
}

export function useVoiceProposals(local: readonly VoicePending[], decided: () => void): Proposals {
  const { standing, client } = useAi();
  const sync = useSync();
  const [brought, setBrought] = useState<readonly VoicePending[] | null>(null);
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);
  const telling = useRef(false);

  const fetch = useCallback(async () => {
    const asked = await client?.ask(polishCall(null), false);
    if (asked?.kind === 'reply' && asked.reply.type === 'polish') setBrought(asked.reply.pending ?? []);
  }, [client]);
  useEffect(() => {
    if (standing === 'ready') void fetch();
  }, [standing, fetch]);

  const decide = useCallback(
    async (item: VoicePending, choice: CloseDecision) => {
      if (!client || telling.current) return false;
      telling.current = true;
      setBusy(true);
      try {
        const call = closeCall(item.workId, item.branchId, newRequestId(), { kind: 'decide', proposalId: item.id, choice });
        const asked = await client.ask(call, true);
        const took = asked.kind === 'reply' && asked.reply.type === 'close';
        setFailed(!took);
        if (took) {
          sync.now('saved');
          decided();
          await fetch();
        }
        return took;
      } finally {
        telling.current = false;
        setBusy(false);
      }
    },
    [client, sync, decided, fetch],
  );
  return { items: brought ?? local, busy, failed, decide };
}
