// The AI through the Mac as one piece of state: how the Mac stands, what waits in the queue, and the client that asks. It lives above the
// screens so that what she asked while the Mac was away is sent when they meet, whichever screen she is on.
import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';

import { AiClient, type AiSpace, type LinkParts } from '../model/ai-client';
import { standingOf, whoAnswers, type Queued, type Standing } from '../model/ai';
import { attemptsFor } from '../model/link';
import { deviceName, ownKeys, useHub } from './hub-context';
import { useSpace } from './space-context';

/** How often what waits is offered to a Mac that answers. */
const RETRY_MS = 8_000;

export interface Ai {
  readonly standing: Standing;
  /** Who answers, as the whole screen's box names it. */
  readonly who?: string;
  readonly queue: readonly Queued[];
  /** Null until a space is open. */
  readonly client: AiClient | null;
  /** Reads the queue again, after something was asked or taken. */
  readonly refresh: () => void;
  /** Sends what waits, when the Mac can be reached. */
  readonly flush: () => Promise<void>;
  /** Told when the Mac took a queued request: the conversation it started. */
  readonly onSent: (listener: (sent: { id: string; conversationId: string; workId: string; branchId: string }) => void) => () => void;
}

const Context = createContext<Ai>({ standing: 'none', queue: [], client: null, refresh: () => undefined, flush: () => Promise.resolve(), onSent: () => () => undefined });

export const useAi = (): Ai => useContext(Context);

type SentListener = Parameters<Ai['onSent']>[0];

export function AiProvider({ children }: { children: ReactNode }) {
  const { mac, state: link, facts } = useHub();
  const { space, reload } = useSpace();
  const [queue, setQueue] = useState<readonly Queued[]>([]);
  const listeners = useRef(new Set<SentListener>());

  // The Mac is read when a request goes out, not when the client is made: a screen that kept the client from before the Mac was read
  // from the Keychain still reaches it.
  const macNow = useRef(mac);
  macNow.current = mac;
  const client = useMemo(() => {
    if (!space) return null;
    const links = async (): Promise<readonly LinkParts[] | null> => {
      const saved = macNow.current;
      if (!saved) return null;
      const keys = await ownKeys();
      return attemptsFor(saved, []).map((attempt) => ({
        keyDer: keys.keyDer,
        certificateDer: keys.certificateDer,
        fingerprint: saved.fingerprint,
        port: attempt.port,
        addresses: [...attempt.addresses],
        deviceName: deviceName(),
      }));
    };
    return new AiClient(space as unknown as AiSpace, links);
  }, [space]);

  const refresh = useCallback(() => {
    try {
      setQueue(client ? client.queue() : []);
    } catch {
      setQueue([]);
    }
  }, [client]);

  const flush = useCallback(async () => {
    if (!client) return;
    const flushed = await client.flush();
    refresh();
    if (!flushed) return;
    for (const sent of flushed.sent) for (const listener of [...listeners.current]) listener(sent);
    if (flushed.sent.length > 0) reload();
  }, [client, refresh, reload]);

  useEffect(refresh, [refresh]);
  // The Mac coming back: what waited is sent, once.
  useEffect(() => {
    if (link.kind === 'connected' && client && client.queue().some((item) => item.state === 'waiting')) void flush();
  }, [link, client, flush]);

  // A request the Mac could not take yet (it was busy, or came back a moment later) is tried again while the Mac answers.
  useEffect(() => {
    if (link.kind !== 'connected' || !client || !queue.some((item) => item.state === 'waiting')) return undefined;
    const timer = setInterval(() => void flush(), RETRY_MS);
    return () => clearInterval(timer);
  }, [link, client, queue, flush]);

  const onSent = useCallback((listener: SentListener) => {
    listeners.current.add(listener);
    return () => {
      listeners.current.delete(listener);
    };
  }, []);

  const value = useMemo<Ai>(() => ({ standing: standingOf(link, facts), who: whoAnswers(facts), queue, client, refresh, flush, onSent }), [link, facts, queue, client, refresh, flush, onSent]);
  return <Context.Provider value={value}>{children}</Context.Provider>;
}
