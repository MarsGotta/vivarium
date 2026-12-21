// The draft the Mac's team writes for the part (P9): she asks, the Mac writes it on its own copy, and the draft appears over her text
// with the exact words, to accept, ask again or discard. Accepting is the Mac's engine inserting it into the part; the change reaches this
// phone by a sync. Nothing of the draft is in her file until she accepts.
import { useCallback, useEffect, useRef, useState } from 'react';
import type { DraftCursor, DraftState } from '@engine/bindings';

import { useAi } from '../lib/ai-context';
import { draftCall, requestDraft, refusalText } from '../model/ai';
import { ai as words } from '../model/copy';
import type { ReviewPorts } from './use-review';

const POLL_MS = 2_000;

export type DraftController = ReturnType<typeof useDraft>;

export function useDraft(ports: ReviewPorts) {
  const { work, part, reread } = ports;
  const { client, refresh } = useAi();
  const [state, setState] = useState<DraftState | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const polling = useRef(false);

  const read = useCallback(async (syncFirst = false) => {
    if (!client) return null;
    const answer = await client.ask(JSON.stringify({ type: 'draftState', workId: work, branchId: part }), syncFirst);
    if (answer.kind === 'reply' && answer.reply.type === 'draft') {
      setState(answer.reply.state);
      return answer.reply.state;
    }
    // A Mac that refuses to say where the draft stands says why; one that does not answer is the queue's to tell.
    if (answer.kind === 'reply' && answer.reply.type === 'refused') setTrouble(`${refusalText(answer.reply.reason)} (${answer.reply.detail})`);
    return null;
  }, [client, work, part]);

  const poll = useCallback(async () => {
    if (polling.current) return;
    polling.current = true;
    for (let round = 0; round < 300; round += 1) {
      const now = await read();
      if (!now || now.stage !== 'thinking') break;
      await new Promise((resolve) => setTimeout(resolve, POLL_MS));
    }
    polling.current = false;
  }, [read]);

  useEffect(() => {
    setState(null);
    setTrouble(null);
  }, [work, part]);

  /** Asks the Mac for a draft; away from the Mac it waits in the queue. */
  const ask = useCallback(
    async (direction: string, cursor: DraftCursor | null = null): Promise<boolean> => {
      if (!client || !direction.trim()) return false;
      setTrouble(null);
      const sent = await client.submit(draftCall(work, part, requestDraft(direction, cursor)), part);
      refresh();
      if (sent.kind === 'sent') void poll();
      return true;
    },
    [client, work, part, refresh, poll],
  );

  const act = useCallback(
    async (action: unknown, then?: () => void) => {
      if (!client) return;
      setBusy(true);
      setTrouble(null);
      const answer = await client.ask(draftCall(work, part, action), true);
      if (answer.kind === 'away') setTrouble(words.decisionNeedsMac);
      else if (answer.reply.type === 'draft') {
        setState(answer.reply.state);
        then?.();
        if (answer.reply.state.stage === 'thinking') void poll();
      } else if (answer.reply.type === 'refused') setTrouble(refusalText(answer.reply.reason));
      setBusy(false);
    },
    [client, work, part, poll],
  );

  const accept = useCallback(
    (id: string) =>
      act({ kind: 'accept', id }, () => {
        // The Mac inserted it; a read after a sync brings the part here.
        void read(true).then(reread);
      }),
    [act, read, reread],
  );
  const again = useCallback((id: string) => act({ kind: 'again', id, model: null }), [act]);
  const discard = useCallback((id: string) => act({ kind: 'discard', id }), [act]);

  return { state, trouble, busy, ask, accept, again, discard, load: read, resume: poll };
}
