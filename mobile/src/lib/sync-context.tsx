// The phone's side of keeping its space and the Mac's the same, as one piece of state: when a sync runs (the app coming forward, a few
// seconds after a save, a choice, the first copy), how far it has got, what waits for the author and the sheet where she chooses. The
// channel, the merge and every rule are the Rust engine's, reached through `Space`; the rules of timing are `model/sync.ts`.
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { AppState } from 'react-native';
import { syncProgress } from 'vivarium-bridge';

import { attemptsFor, problemOfError } from '../model/link';
import {
  NO_SYNC,
  SyncSchedule,
  parseProgress,
  parseSyncState,
  startsFirstCopy,
  syncLine,
  syncProblemOf,
  type Progress,
  type SyncLine,
  type SyncProblem,
  type SyncStateView,
  type Why,
} from '../model/sync';
import { deviceName, ownKeys, useHub } from './hub-context';
import { onSaved } from './sync-events';
import { useSpace } from './space-context';
import { Context, type Sync } from './use-sync';

/** How often the running sync is asked how far it has got. */
const POLL_MS = 500;
/** How long after a save the pending state is read again. */
const REREAD_MS = 1_500;

export function SyncProvider({ children }: { children: ReactNode }) {
  const { mac, state: link, refresh } = useHub();
  const { space, reading, reload } = useSpace();
  const [state, setState] = useState<SyncStateView>(NO_SYNC);
  const [running, setRunning] = useState(false);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [firstCopy, setFirstCopy] = useState(false);
  const [problem, setProblem] = useState<SyncProblem | null>(null);
  const [sheetOpen, setSheetOpen] = useState(false);
  const live = useRef({ running: false, link, paired: mac !== null });
  live.current = { running: live.current.running, link, paired: mac !== null };
  const wantForeground = useRef(true);

  const readState = useCallback(() => {
    if (!space) return;
    try {
      setState(parseSyncState(space.syncState()));
    } catch {
      // A phone with no space open has nothing to say.
    }
  }, [space]);

  const run = useCallback(
    async (why: Why) => {
      if (!space || !mac || live.current.running) return;
      live.current = { ...live.current, running: true };
      setRunning(true);
      const empty = (reading?.works.length ?? 0) === 0;
      setFirstCopy(why === 'first-copy' || (empty && !state.based));
      const poll = setInterval(() => setProgress(parseProgress(syncProgress())), POLL_MS);
      try {
        const keys = await ownKeys();
        let received = false;
        let failed: unknown = null;
        for (const attempt of attemptsFor(mac, [])) {
          try {
            failed = null;
            const text = await space.syncWithMac(keys.keyDer, keys.certificateDer, mac.fingerprint, attempt.port, [...attempt.addresses], deviceName());
            const report = JSON.parse(text) as { received: number; removed: number };
            received = report.received > 0 || report.removed > 0;
            break;
          } catch (error) {
            failed = error;
            // Only a Mac that does not answer is tried at another address; anything else is for the next sync.
            if (problemOfError(error) !== 'unreachable') break;
          }
        }
        if (received) reload();
        setProblem(failed ? syncProblemOf(failed) : null);
        // The Mac is away, or does not know this device or its version: meeting it again says which.
        if (failed && !syncProblemOf(failed)) void refresh();
      } catch {
        // What was done stays done; the next sync goes on from there.
        setProblem('failed');
      } finally {
        clearInterval(poll);
        live.current = { ...live.current, running: false };
        setRunning(false);
        setProgress(null);
        setFirstCopy(false);
        readState();
      }
    },
    [space, mac, reading, state.based, reload, readState, refresh],
  );

  const schedule = useRef<SyncSchedule | null>(null);
  const runRef = useRef(run);
  runRef.current = run;
  useEffect(() => {
    schedule.current = new SyncSchedule(
      (why) => void runRef.current(why),
      () => live.current,
      { set: (action, ms) => setTimeout(action, ms), clear: (handle) => clearTimeout(handle as ReturnType<typeof setTimeout>) },
    );
    return () => schedule.current?.cancel();
  }, []);

  const now = useCallback((why: Why = 'manual') => schedule.current?.ask(why), []);

  useEffect(readState, [readState]);

  // The app coming forward: the Mac is met again, and once it answers the sync runs.
  useEffect(() => {
    const subscription = AppState.addEventListener('change', (next) => {
      if (next !== 'active') return;
      wantForeground.current = true;
      void refresh();
    });
    return () => subscription.remove();
  }, [refresh]);

  useEffect(() => {
    if (link.kind !== 'connected') return;
    if (wantForeground.current) {
      wantForeground.current = false;
      schedule.current?.ask('foreground');
    }
  }, [link]);

  // A phone with no works and a paired Mac asks for the Mac's space by itself.
  const works = reading?.works.length ?? 0;
  useEffect(() => {
    if (startsFirstCopy({ paired: mac !== null, works, based: state.based, running, link, failed: problem !== null })) schedule.current?.ask('first-copy');
  }, [mac, works, state.based, running, link, problem]);

  // A save is worth passing a few seconds later.
  useEffect(() => {
    let reread: ReturnType<typeof setTimeout> | null = null;
    const off = onSaved(() => {
      if (reread) clearTimeout(reread);
      reread = setTimeout(readState, REREAD_MS);
      schedule.current?.ask('saved');
    });
    return () => {
      off();
      if (reread) clearTimeout(reread);
    };
  }, [readState]);

  const resolve = useCallback(
    (path: string, choice: 'mine' | 'mac', note?: string | null) => {
      if (!space) return;
      try {
        if (note) space.resolveNoteConflict(path, note, choice);
        else space.resolveSyncConflict(path, choice);
      } catch {
        return;
      }
      readState();
      reload();
      schedule.current?.ask('choice');
    },
    [space, readState, reload],
  );

  const line = useMemo(() => syncLine({ state, running, progress, link, problem }), [state, running, progress, link, problem]);
  const value = useMemo<Sync>(
    () => ({
      state,
      running,
      progress,
      line,
      problem,
      firstCopy,
      now,
      resolve,
      sheetOpen,
      openSheet: () => setSheetOpen(true),
      closeSheet: () => setSheetOpen(false),
    }),
    [state, running, progress, line, problem, firstCopy, now, resolve, sheetOpen],
  );
  return <Context.Provider value={value}>{children}</Context.Provider>;
}
