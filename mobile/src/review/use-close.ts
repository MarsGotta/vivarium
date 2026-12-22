// The close of a cycle from the phone. What the Mac's team prepared waits in the Mac's hidden files, which no sync carries, so the
// phone reads the close from the Mac, each proposal with the exact text it would write, and the Mac's engine carries out her
// decisions and «Terminar», once each. What they write reaches this device by the sync that follows.
import { useCallback, useEffect, useRef, useState, type RefObject } from 'react';
import type { CloseDecision } from '@engine/bindings';
import { es } from '@ui/copy/es';

import { useAi } from '../lib/ai-context';
import { useSync } from '../lib/use-sync';
import { refusalText } from '../model/ai';
import { newRequestId } from '../model/ai-client';
import { closeAway, closeCall, type CloseReply, type CloseStep } from '../model/close';
import { ai as aiWords, close as words } from '../model/copy';

/** How often the screen asks how the preparation goes. */
const FOLLOW_MS = 3_000;

interface Place {
  readonly visible: boolean;
  readonly work: string;
  readonly part: string;
  /** Saves what she typed, so that the sync before a step carries it. */
  readonly saver?: RefObject<{ flush(): Promise<unknown> } | null>;
}

/** Why the Mac did not carry out a step, in the desktop's words where it has them. */
function whyNot(step: CloseStep, reason: string): string {
  if (reason === 'invalid' || reason === 'bad') {
    if (step.kind === 'decide') return es.cycleClose.decisionFailed;
    if (step.kind === 'finish') return es.cycleClose.versionFailed;
    return step.kind === 'read' ? words.missing : words.failed;
  }
  return step.kind === 'decide' && reason === 'stale' ? es.cycleClose.stale : refusalText(reason);
}

export function useClose({ visible, work, part, saver }: Place) {
  const { client, standing } = useAi();
  const sync = useSync();
  const [answer, setAnswer] = useState<CloseReply | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);
  const [round, setRound] = useState(0);
  const away = closeAway(standing);
  const here = visible && away === null ? `${work}/${part}` : null;
  const place = useRef(here);
  place.current = here;
  /** The id of each step whose answer did not come: asked again, it is the same request. */
  const unanswered = useRef(new Map<string, string>());

  const ask = useCallback(
    async (step: CloseStep, syncFirst: boolean): Promise<boolean> => {
      if (!client) return false;
      const asked = `${work}/${part}`;
      const key = `${asked} ${JSON.stringify(step)}`;
      const id = step.kind === 'read' ? '' : (unanswered.current.get(key) ?? newRequestId());
      if (id) unanswered.current.set(key, id);
      const got = await client.ask(closeCall(work, part, id, step), syncFirst);
      if (got.kind === 'reply') unanswered.current.delete(key);
      if (place.current !== asked) return false;
      if (got.kind === 'reply' && got.reply.type === 'close') {
        setAnswer(got.reply);
        return true;
      }
      setTrouble(got.kind === 'away' ? words.standing.away : whyNot(step, got.reply.type === 'refused' ? got.reply.reason : 'bad'));
      return false;
    },
    [client, work, part],
  );

  // Opening the screen, or the Mac coming back while it is open: the close as the Mac holds it, over her latest text.
  useEffect(() => {
    setAnswer(null);
    setTrouble(null);
    if (!here) return;
    void (async () => {
      await saver?.current?.flush();
      await ask({ kind: 'read' }, true);
    })();
  }, [here, ask, saver]);

  // While the Mac's team prepares it, the screen asks again by itself.
  const running = answer?.running === true;
  useEffect(() => {
    if (!running || !here) return undefined;
    const again = async () => {
      if (await ask({ kind: 'read' }, false)) setTrouble(null);
      setRound((count) => count + 1);
    };
    const timer = setTimeout(() => void again(), FOLLOW_MS);
    return () => clearTimeout(timer);
  }, [running, round, here, ask]);

  /** Carries out steps one after the other until one is not taken, then reads the close as it was left. */
  const carry = useCallback(
    async (steps: readonly CloseStep[]): Promise<boolean> => {
      if (saving) return false;
      setSaving(true);
      setTrouble(null);
      try {
        for (const [index, step] of steps.entries()) {
          if (await ask(step, index === 0)) continue;
          // The Mac may have carried it out although its answer did not come.
          await ask({ kind: 'read' }, false);
          return false;
        }
        return true;
      } finally {
        setSaving(false);
        // The Mac wrote it: a sync brings it here.
        sync.now();
      }
    },
    [ask, saving, sync],
  );

  const decide = useCallback(
    (ids: readonly string[], choice: CloseDecision) => carry(ids.map((proposalId) => ({ kind: 'decide', proposalId, choice }))),
    [carry],
  );
  const prepare = useCallback(() => carry([{ kind: 'prepare' }]), [carry]);
  const finish = useCallback(async (): Promise<boolean> => {
    if (answer?.close.proposals.some((item) => item.status === 'pending')) {
      setTrouble(es.cycleClose.pendingBeforeFinish);
      return false;
    }
    return carry([{ kind: 'finish' }]);
  }, [answer, carry]);

  return { answer, trouble: away ?? trouble, saving, decide, prepare, finish };
}

export type CloseController = ReturnType<typeof useClose>;
