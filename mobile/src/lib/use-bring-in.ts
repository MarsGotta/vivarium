// «Traer un árbol» as one piece of state: the folder she picked and copied, what the phone reads of it, the Mac's view of it and
// each step she asks the Mac. The copy and the phone's own reading are the bridge's; every decision, the proposal, applying and
// undoing are the Mac's engine's, and the result of applying reaches the phone by a sync. Nothing here converts a file.
import type { ConflictTexts, Migration } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { router } from 'expo-router';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { bringInProgress } from 'vivarium-bridge';

import { refusalText } from '../model/ai';
import type { LinkParts } from '../model/ai-client';
import {
  copyFailure,
  follows,
  leftLine,
  problemLine,
  standingOf,
  viewOf,
  type BringInReply,
  type MacView,
  type Standing,
} from '../model/bring-in';
import { BringInClient, type BringInCall, type BringInSpace } from '../model/bring-in-client';
import type { Device } from '../model/copy';
import { attemptsFor, type SavedMac } from '../model/link';
import { deviceName, ownKeys, useHub } from './hub-context';
import { pickFolder } from './pick-folder';
import { useSpace } from './space-context';
import { useSync } from './use-sync';

/** How often the Mac is asked again while the AI reads the folder or the Mac converts it. */
const FOLLOW_MS = 1_500;
/** How often the copy is asked how far it has got. */
const COPY_POLL_MS = 300;

export interface BringIn {
  readonly standing: Standing;
  readonly view: Migration | null;
  readonly mac: MacView | null;
  readonly folder: string | null;
  /** Where the folder came from, as Files names it. */
  readonly from: string;
  readonly copying: { readonly done: number; readonly total: number } | null;
  readonly notice: string | null;
  readonly busy: boolean;
  /** Whether the phone has looked for a folder that waits: until then nothing is picked by itself. */
  readonly settled: boolean;
  readonly pick: () => void;
  readonly propose: () => void;
  readonly step: (call: BringInCall) => void;
  readonly apply: () => void;
  readonly undo: () => void;
  readonly texts: (path: string) => Promise<ConflictTexts | null>;
  readonly openTree: () => void;
}

async function linksFor(saved: SavedMac | null): Promise<readonly LinkParts[] | null> {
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
}

function parseCopying(json: string | undefined): { done: number; total: number } | null {
  if (!json) return null;
  try {
    return JSON.parse(json) as { done: number; total: number };
  } catch {
    return null;
  }
}

/** The phone's own id for a request that starts a run on the Mac, which the Mac runs once. */
const requestId = (): string => `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`;

/** The client, the folder and what the phone and the Mac say of it. */
function useReadings(initial: string | null) {
  const { space } = useSpace();
  const { mac: saved } = useHub();
  const savedNow = useRef(saved);
  savedNow.current = saved;
  const client = useMemo(() => (space ? new BringInClient(space as unknown as BringInSpace, () => linksFor(savedNow.current)) : null), [space]);
  const [folder, setFolder] = useState<string | null>(initial);
  const [local, setLocal] = useState<Migration | null>(null);
  const [mac, setMac] = useState<MacView | null>(null);
  const [from, setFrom] = useState('');
  const [settled, setSettled] = useState(initial !== null);
  // The folder: the one asked for, else the first the phone holds to bring in.
  useEffect(() => {
    if (!client || folder) return;
    const waiting = client.offers().find((offer) => offer.stage !== 'done');
    if (waiting) setFolder(waiting.folder);
    setSettled(true);
  }, [client, folder]);
  useEffect(() => {
    if (!client || !folder) return;
    setLocal(client.local(folder));
    setFrom(client.from()[folder] ?? folder);
  }, [client, folder]);
  return { client, folder, setFolder, local, setLocal, mac, setMac, from, setFrom, settled };
}

export function useBringIn(initial: string | null, device: Device): BringIn {
  const { reload, choose } = useSpace();
  const { state: link } = useHub();
  const sync = useSync();
  const { client, folder, setFolder, local, setLocal, mac, setMac, from, setFrom, settled } = useReadings(initial);
  const [copying, setCopying] = useState<{ done: number; total: number } | null>(null);
  const [isCopying, setIsCopying] = useState(false);
  const [notice, setNotice] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);

  const ask = useCallback(
    async (call: BringInCall, syncFirst = false): Promise<BringInReply | null> => {
      if (!client) return null;
      const answer = await client.ask(call, syncFirst);
      if (answer.kind === 'away') {
        setMac(null);
        return null;
      }
      const reply = answer.reply;
      if (reply.type === 'view') setMac({ migration: reply.migration, asking: reply.asking });
      else if (reply.type === 'refused' && reply.reason === 'notFound') setMac(null);
      else if (reply.type === 'refused') setNotice(refusalText(reply.reason));
      return reply;
    },
    [client, setMac],
  );

  const refresh = useCallback((syncFirst: boolean) => (folder ? ask({ type: 'view', folder }, syncFirst) : Promise.resolve(null)), [ask, folder]);

  // The Mac met: it is asked how the folder stands, after a sync that carries the copy to it.
  useEffect(() => {
    if (link.kind === 'connected' && folder) void refresh(true);
  }, [link.kind, folder, refresh]);

  const standing = standingOf(local, mac, isCopying);
  // While the AI reads the folder or the Mac converts it, the screen asks again by itself.
  useEffect(() => {
    if (!follows(standing)) return undefined;
    const timer = setInterval(() => void refresh(false), FOLLOW_MS);
    return () => clearInterval(timer);
  }, [standing, refresh]);

  // The Mac converted: its result reaches the phone by the next sync.
  const { now } = sync;
  useEffect(() => {
    if (standing === 'done') now('manual');
  }, [standing, now]);

  const pick = useCallback(async () => {
    if (!client || isCopying) return;
    const picked = await pickFolder(device);
    if (!picked) return;
    setIsCopying(true);
    setNotice(null);
    setMac(null);
    const poll = setInterval(() => setCopying(parseCopying(bringInProgress())), COPY_POLL_MS);
    try {
      const copied = await client.copy(picked.path, picked.shownAs);
      setFolder(copied.folder);
      setFrom(picked.shownAs);
      setLocal(client.local(copied.folder));
      setNotice(leftLine(copied));
    } catch (error) {
      setNotice(copyFailure(error));
    } finally {
      clearInterval(poll);
      setIsCopying(false);
      setCopying(null);
    }
  }, [client, isCopying, device, setFolder, setFrom, setLocal, setMac]);

  const during = useCallback(
    async (work: () => Promise<void>) => {
      if (busy) return;
      setBusy(true);
      setNotice(null);
      try {
        await work();
      } finally {
        setBusy(false);
      }
    },
    [busy],
  );

  const propose = useCallback(() => {
    if (!folder) return;
    void during(async () => {
      await ask({ type: 'propose', id: requestId(), folder }, true);
      await refresh(false);
    });
  }, [folder, during, ask, refresh]);

  const step = useCallback(
    (call: BringInCall) =>
      void during(async () => {
        await ask(call);
      }),
    [during, ask],
  );

  const apply = useCallback(() => {
    if (!folder) return;
    void during(async () => {
      const reply = await ask({ type: 'apply', folder });
      if (reply?.type === 'applied') setNotice(problemLine(reply.problem));
      await refresh(false);
    });
  }, [folder, during, ask, refresh]);

  const undo = useCallback(() => {
    if (!folder) return;
    void during(async () => {
      const reply = await ask({ type: 'undo', folder });
      if (reply?.type === 'undone' && reply.kept.length > 0) setNotice(fill(es.bringIn.undoKept, { files: reply.kept.join(', ') }));
      await refresh(false);
      now('manual');
    });
  }, [folder, during, ask, refresh, now]);

  const texts = useCallback(
    async (path: string) => {
      if (!folder) return null;
      const reply = await ask({ type: 'conflictTexts', folder, path });
      return reply?.type === 'texts' ? reply.texts : null;
    },
    [folder, ask],
  );

  const openTree = useCallback(() => {
    if (!folder) return;
    reload();
    choose(folder);
    router.navigate('/ramas');
  }, [folder, reload, choose]);

  return {
    standing,
    view: viewOf(local, mac),
    mac,
    folder,
    from,
    copying,
    notice,
    busy,
    settled,
    pick: () => void pick(),
    propose,
    step,
    apply,
    undo,
    texts,
    openTree,
  };
}
