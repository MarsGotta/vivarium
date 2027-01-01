// «Añadir árbol» as one piece of state: the folder she picked and copied, what the phone reads of it, the Mac's view of it and
// each step she asks the Mac. The copy and the phone's own reading are the bridge's; every decision, the proposal, applying and
// undoing are the Mac's engine's, and the result of applying reaches the phone by a sync. Nothing here converts a file.
import type { ConflictTexts, Migration } from '@engine/bindings';
import { es, fill } from '@ui/copy/es';
import { router } from 'expo-router';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { bringInProgress } from 'vivarium-bridge';

import { refusalText } from '../team/ai';
import { newRequestId } from '../team/ai-client';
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
} from './bring-in';
import { BringInClient, type BringInCall } from './bring-in-client';
import type { Device } from '../../copy/copy';
import type { Outcome } from '../../platform/waits';
import { useHub } from '../phone/hub-context';
import { linksFor } from '../phone/mac-links';
import { pickFolder } from '../../platform/pick-folder';
import { useSpace } from '../../space/space-context';
import { useFresh } from '../../space/use-fresh';
import { useSync } from '../phone/use-sync';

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
  // Each of these asks the Mac, and ends with the reason when the Mac refuses.
  readonly propose: () => Promise<Outcome>;
  readonly step: (call: BringInCall) => Promise<Outcome>;
  /** The same step, chosen from a sheet: with no button to say it beside, what the Mac refuses is said under the list. */
  readonly change: (call: BringInCall) => void;
  readonly apply: () => Promise<Outcome>;
  readonly undo: () => Promise<Outcome>;
  readonly texts: (path: string) => Promise<ConflictTexts | null>;
  readonly openTree: () => void;
}

function parseCopying(json: string | undefined): { done: number; total: number } | null {
  if (!json) return null;
  try {
    return JSON.parse(json) as { done: number; total: number };
  } catch {
    return null;
  }
}

/** Why the Mac did not do it, for the button that asked. A Mac that is away, or without the folder, is said by the screen's own state. */
function refusedBy(reply: BringInReply | null): Outcome {
  return reply?.type === 'refused' && reply.reason !== 'notFound' ? { failed: refusalText(reply.reason) } : undefined;
}

/** The client, the folder and what the phone and the Mac say of it. */
function useReadings(initial: string | null, another: boolean) {
  const { space } = useSpace();
  const { mac: saved } = useHub();
  const savedNow = useRef(saved);
  savedNow.current = saved;
  const client = useMemo(() => (space ? new BringInClient(space, () => linksFor(savedNow.current)) : null), [space]);
  const [folder, setFolder] = useState<string | null>(initial);
  const [local, setLocal] = useState<Migration | null>(null);
  const [mac, setMac] = useState<MacView | null>(null);
  const [from, setFrom] = useState('');
  const [settled, setSettled] = useState(initial !== null);
  const [reading, returns] = useFresh();
  // The folder: the one asked for, else the first the phone holds to bring in.
  useEffect(() => {
    if (!client || folder) return;
    // «Elegir otra carpeta…»: the picker opens even while a folder waits.
    if (another) return setSettled(true);
    const waiting = client.offers().find((offer) => offer.stage !== 'done');
    if (waiting) setFolder(waiting.folder);
    setSettled(true);
  }, [client, folder, another]);
  useEffect(() => {
    if (!client || !folder) return;
    setLocal(client.local(folder));
    setFrom(client.from()[folder] ?? folder);
  }, [client, folder, reading, returns]);
  return { client, folder, setFolder, local, setLocal, mac, setMac, from, setFrom, settled };
}

export function useBringIn(initial: string | null, device: Device, another = false): BringIn {
  const { choose } = useSpace();
  const { state: link } = useHub();
  const sync = useSync();
  const { client, folder, setFolder, local, setLocal, mac, setMac, from, setFrom, settled } = useReadings(initial, another);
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
      return reply;
    },
    [client, setMac],
  );

  const say = useCallback((outcome: Outcome) => {
    if (outcome && 'failed' in outcome) setNotice(outcome.failed);
  }, []);

  const refresh = useCallback(async (syncFirst: boolean) => {
    if (folder) say(refusedBy(await ask({ type: 'view', folder }, syncFirst)));
  }, [ask, folder, say]);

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
    async (work: () => Promise<Outcome>): Promise<Outcome> => {
      if (busy) return undefined;
      setBusy(true);
      setNotice(null);
      try {
        return await work();
      } finally {
        setBusy(false);
      }
    },
    [busy],
  );

  const propose = useCallback(async () => {
    if (!folder) return undefined;
    return during(async () => {
      const reply = await ask({ type: 'propose', id: newRequestId(), folder }, true);
      await refresh(false);
      return refusedBy(reply);
    });
  }, [folder, during, ask, refresh]);

  const step = useCallback(
    (call: BringInCall) => during(async () => refusedBy(await ask(call))),
    [during, ask],
  );
  const change = useCallback((call: BringInCall) => void step(call).then(say), [step, say]);

  const apply = useCallback(async () => {
    if (!folder) return undefined;
    return during(async () => {
      const reply = await ask({ type: 'apply', folder });
      if (reply?.type === 'applied') setNotice(problemLine(reply.problem));
      await refresh(false);
      return refusedBy(reply);
    });
  }, [folder, during, ask, refresh]);

  const undo = useCallback(async () => {
    if (!folder) return undefined;
    return during(async () => {
      const reply = await ask({ type: 'undo', folder });
      if (reply?.type === 'undone' && reply.kept.length > 0) setNotice(fill(es.bringIn.undoKept, { files: reply.kept.join(', ') }));
      await refresh(false);
      now('manual');
      return refusedBy(reply);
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
    choose(folder);
    // Back to the shell this screen is over: `navigate` would put another one on top, with a writing screen of its own.
    router.dismissTo('/ramas');
  }, [folder, choose]);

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
    change,
    apply,
    undo,
    texts,
    openTree,
  };
}
