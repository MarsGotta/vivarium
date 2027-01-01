// «Atribuir con la IA» on the phone: the Mac runs the desktop's attribution of the open canon document (through the queue when the Mac
// is away), the phone follows it as the chat follows a run, and draws the document as the Mac reads it, with what the AI proposed
// beside its lines. Those proposals wait in the Mac's hidden files, which no sync carries, so they come in the answers. Her decision on
// a line is carried out by the Mac's engine, and the line's new text reaches the phone by the sync that follows.
import { useCallback, useEffect, useRef, useState } from 'react';
import type { CanonDocumentView } from '@engine/bindings';
import { es } from '@ui/copy/es';

import { useAi } from '../team/ai-context';
import { useSync } from '../phone/use-sync';
import { refusalText } from '../team/ai';
import { ai as words } from '../../copy/copy';
import type { Outcome } from '../../platform/waits';
import { attributeCall, attributionCall, canonEntry, decideLineCall, type Attribution, type LineDecision } from '../team/entries';

export type AttributionController = ReturnType<typeof useAttribution>;

export function useAttribution(work: string, mine: CanonDocumentView | null) {
  const { client, standing, queue, refresh, onSent } = useAi();
  const sync = useSync();
  const [answer, setAnswer] = useState<Attribution | null>(null);
  const [sending, setSending] = useState(false);
  const [deciding, setDeciding] = useState<string | null>(null);
  const [trouble, setTrouble] = useState<string | null>(null);
  const live = useRef(0);
  const document = mine?.document.id ?? null;

  /** Asks how the attribution stands until it ended, or the screen moved on. */
  const follow = useCallback(
    async (id: string) => {
      if (!client) return;
      const mineNow = ++live.current;
      let seen = 0;
      while (live.current === mineNow) {
        const asked = await client.ask(attributionCall(work, id, seen), false);
        if (live.current !== mineNow || asked.kind === 'away') return;
        if (asked.reply.type !== 'attribution') return setTrouble(asked.reply.type === 'refused' ? refusalText(asked.reply.reason) : words.refusals.bad);
        setAnswer(asked.reply);
        seen = asked.reply.version;
        if (!asked.reply.running) return;
      }
    },
    [client, work],
  );

  /** What is being followed is left: what it answers from now on is dropped. */
  const leave = useCallback(() => void ++live.current, []);
  // The Mac's reading of the open document, with what it holds of an earlier run.
  useEffect(() => {
    setAnswer(null);
    setTrouble(null);
    if (document && standing === 'ready') void follow(document);
    return leave;
  }, [document, standing, follow, leave]);

  // A request that waited was taken by the Mac: its run is followed.
  useEffect(() => onSent((sent) => (sent.conversationId === 'canon' && sent.workId === work && document ? void follow(document) : undefined)), [onSent, work, document, follow]);

  const attribute = useCallback(async () => {
    if (!client || !document || sending) return;
    setTrouble(null);
    setSending(true);
    try {
      const sent = await client.submit(attributeCall(work, document), '');
      if (sent.kind === 'sent') void follow(document);
    } catch {
      // The queue of the device took nothing.
      setTrouble(es.chat.sendError);
    } finally {
      refresh();
      setSending(false);
    }
  }, [client, work, document, sending, refresh, follow]);

  const decide = useCallback(
    async (line: string, action: LineDecision): Promise<Outcome> => {
      if (!client || !document) return undefined;
      setDeciding(line);
      setTrouble(null);
      try {
        const asked = await client.ask(decideLineCall(work, document, line, action), true);
        if (asked.kind === 'away') return { failed: words.decisionNeedsMac };
        if (asked.reply.type !== 'attribution') return { failed: asked.reply.type === 'refused' ? refusalText(asked.reply.reason) : words.decisionFailed };
        setAnswer(asked.reply);
        // The Mac wrote the line in the document: a sync brings its new text here.
        sync.now();
        return undefined;
      } finally {
        setDeciding(null);
      }
    },
    [client, work, document, sync],
  );

  const discard = useCallback(
    (id: string) => {
      client?.discard(id);
      refresh();
    },
    [client, refresh],
  );

  const entry = canonEntry({ mine, answer, queue, standing });
  return { ...entry, answer, running: answer?.running === true, trouble, sending, deciding, attribute, decide, discard };
}
