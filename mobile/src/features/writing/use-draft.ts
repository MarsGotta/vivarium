// The draft the Mac's team writes for the part (P9): she asks, the Mac writes it on its own copy, and the draft appears over her text
// with the exact words, to accept, ask again or discard. Accepting is the Mac's engine inserting it into the part; the change reaches this
// phone by a sync. Nothing of the draft is in her file until she accepts.
import { useCallback, useEffect, useRef, useState } from 'react';
import type { DraftAction, DraftCursor, DraftState } from '@engine/bindings';
import { es } from '@ui/copy/es';

import { useAi } from '../team/ai-context';
import { useStill } from '../../platform/use-still';
import { callText, draftCall, requestDraft, refusalText } from '../team/ai';
import { ai as words } from '../../copy/copy';
import type { Outcome } from '../../platform/waits';
import { useQueued } from '../team/queued';
import type { ReviewPorts } from '../../editor/part-ports';

const POLL_MS = 2_000;

export type DraftController = ReturnType<typeof useDraft>;

export function useDraft(ports: ReviewPorts) {
  const { work, part, reread, saver } = ports;
  const { client, refresh, onSent } = useAi();
  const [state, setState] = useState<DraftState | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  /** The Mac took it, and has not said yet where the draft stands. */
  const [asked, setAsked] = useState(false);
  /** The part whose draft is being polled. */
  const polling = useRef<string | null>(null);
  const still = useStill(`${work}/${part}`);

  const read = useCallback(async (syncFirst = false) => {
    if (!client) return null;
    const answer = await client.ask(callText({ type: 'draftState', workId: work, branchId: part }), syncFirst);
    if (!still()) return null;
    if (answer.kind === 'reply' && answer.reply.type === 'draft') {
      setState(answer.reply.state);
      return answer.reply.state;
    }
    // A Mac that refuses to say where the draft stands says why; one that does not answer is the queue's to tell.
    if (answer.kind === 'reply' && answer.reply.type === 'refused') setTrouble(refusalText(answer.reply.reason));
    return null;
  }, [client, work, part, still]);

  const poll = useCallback(async () => {
    const mine = `${work}/${part}`;
    if (polling.current === mine) return;
    polling.current = mine;
    for (let round = 0; round < 300; round += 1) {
      const now = await read();
      if (!now || now.stage !== 'thinking') break;
      await new Promise((resolve) => setTimeout(resolve, POLL_MS));
    }
    if (polling.current === mine) polling.current = null;
    if (still()) setAsked(false);
  }, [read, work, part, still]);

  useEffect(() => {
    setState(null);
    setTrouble(null);
    setBusy(false);
    setAsked(false);
  }, [work, part]);

  // The one the Mac writes is followed until it is done, whoever asked how it stands and as many times as it stopped answering.
  useEffect(() => {
    if (state?.stage === 'thinking') void poll();
  }, [state, poll]);

  /** The Mac took it, and is asked how it goes from now on. */
  const taken = useCallback(() => {
    setAsked(true);
    void poll();
  }, [poll]);
  // One that waited in the queue, too.
  useEffect(
    () => onSent((sent) => void (sent.conversationId === 'draft' && sent.workId === work && sent.branchId === part && taken())),
    [onSent, work, part, taken],
  );

  /** Asks the Mac for a draft; away from the Mac it waits in the queue. */
  const ask = useCallback(
    async (direction: string, cursor: DraftCursor | null = null): Promise<boolean> => {
      if (!client || !direction.trim()) return false;
      setTrouble(null);
      await saver.current?.flush();
      let going: ReturnType<typeof client.submit>;
      try {
        going = client.submit(draftCall(work, part, requestDraft(direction, cursor)), part);
      } catch {
        if (still()) setTrouble(es.chat.sendError);
        return false;
      }
      // It is kept from this moment: the box over the text says so while the Mac is reached.
      refresh();
      const sent = await going;
      if (sent.kind === 'sent' && still()) taken();
      refresh();
      return true;
    },
    [client, work, part, still, saver, refresh, taken],
  );

  const act = useCallback(
    async (action: DraftAction, then?: () => void): Promise<Outcome> => {
      if (!client) return undefined;
      setBusy(true);
      setTrouble(null);
      // What she typed is in the file, and so on the Mac, before it writes.
      await saver.current?.flush();
      const answer = await client.ask(draftCall(work, part, action), true);
      if (!still()) {
        // The Mac did it all the same: what it wrote is still brought here.
        if (answer.kind === 'reply' && answer.reply.type === 'draft') then?.();
        return undefined;
      }
      setBusy(false);
      if (answer.kind === 'away') return { failed: words.decisionNeedsMac };
      if (answer.reply.type !== 'draft') return { failed: answer.reply.type === 'refused' ? refusalText(answer.reply.reason) : words.decisionFailed };
      setState(answer.reply.state);
      then?.();
      return undefined;
    },
    [client, work, part, still, saver],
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
  /** Stops the one the Mac is writing. */
  const stop = useCallback(() => act({ kind: 'stop' }), [act]);

  /** Those asked for here that wait for the Mac, or that it could not write. */
  const queued = useQueued('draft', ports);

  return { state, trouble, busy, asked, queued, ask, accept, again, discard, stop, load: read, resume: poll };
}
