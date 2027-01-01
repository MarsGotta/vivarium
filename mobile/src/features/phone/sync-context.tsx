// The phone's side of keeping its space and the Mac's the same, as one piece of state: when a sync runs (the app coming forward, a few
// seconds after a save, a choice, the first copy, a Mac that is back), how far it has got, what waits for the author and the sheet where she chooses. The
// channel, the merge and every rule are the Rust engine's, reached through `Space`; the rules of timing are `features/phone/sync.ts`.
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { AppState } from 'react-native';
import { syncProgress } from 'vivarium-bridge';

import { attemptsFor, problemOfError } from './link';
import {
  NO_SYNC,
  RETRY_MS,
  SyncSchedule,
  isAway,
  isPassing,
  parseProgress,
  parseSyncState,
  startsFirstCopy,
  syncLine,
  syncProblemOf,
  type Progress,
  type SyncProblem,
  type SyncStateView,
  type Why,
} from './sync';
import { deviceName, ownKeys, useHub } from './hub-context';
import { onSaved } from '../../space/sync-events';
import { useSpace } from '../../space/space-context';
import { Context, type Sync } from './use-sync';

/** How often the running sync is asked how far it has got. */
const POLL_MS = 500;
/** How long after a save the pending state is read again. */
const REREAD_MS = 1_500;

export function SyncProvider({ children }: { children: ReactNode }) {
  const { mac, state: link, refresh } = useHub();
  const { space, reading, reload, arrivals } = useSpace();
  const [state, setState] = useState<SyncStateView>(NO_SYNC);
  const [running, setRunning] = useState(false);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [firstCopy, setFirstCopy] = useState(false);
  const [problem, setProblem] = useState<SyncProblem | null>(null);
  const [sheetOpen, setSheetOpen] = useState(false);
  const [choosing, setChoosing] = useState(false);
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

  const schedule = useRef<SyncSchedule | null>(null);
  const run = useCallback(
    async (why: Why) => {
      if (!space || !mac || live.current.running) return;
      live.current = { ...live.current, running: true };
      setRunning(true);
      const empty = (reading?.works.length ?? 0) === 0;
      setFirstCopy(why === 'first-copy' || (empty && !state.based));
      let how: 'well' | 'stopped' | 'refused' = 'refused';
      const poll = setInterval(() => setProgress(parseProgress(syncProgress())), POLL_MS);
      try {
        const keys = await ownKeys();
        let failed: unknown = null;
        for (const attempt of attemptsFor(mac, [])) {
          try {
            failed = null;
            await space.syncWithMac(keys.keyDer, keys.certificateDer, mac.fingerprint, attempt.port, [...attempt.addresses], deviceName());
            break;
          } catch (error) {
            failed = error;
            // Only a Mac that does not answer is tried at another address; anything else is for the next sync.
            if (problemOfError(error) !== 'unreachable') break;
          }
        }
        const stopped = failed ? syncProblemOf(failed) : null;
        setProblem(stopped);
        how = !failed ? 'well' : isPassing(stopped) ? 'stopped' : 'refused';
        // The Mac is away, or does not know this device or its version, or has another space open: meeting it again says which.
        if (failed && (!stopped || stopped === 'otherSpace')) void refresh();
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
        schedule.current?.ended(how);
      }
    },
    [space, mac, reading, state.based, readState, refresh],
  );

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

  // A request for the Mac may have synced too, and brought what waits for her choice.
  useEffect(readState, [readState, arrivals]);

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
    // A Mac that comes back may have changed too: it is as if the app came forward.
    if (isAway(link)) wantForeground.current = true;
    if (link.kind !== 'connected') return;
    if (wantForeground.current) {
      wantForeground.current = false;
      schedule.current?.ask('foreground');
    } else schedule.current?.met();
  }, [link]);

  // She may write for hours without leaving the app: a Mac that was away is looked for, and what did not pass is tried again.
  const again = useRef<() => void>(() => undefined);
  again.current = () => {
    if (!mac || AppState.currentState !== 'active') return;
    if (isAway(link)) void refresh(true);
    else schedule.current?.again();
  };
  useEffect(() => {
    const timer = setInterval(() => again.current(), RETRY_MS);
    return () => clearInterval(timer);
  }, []);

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
    async (path: string, choice: 'mine' | 'mac', stamp: string, note?: string | null) => {
      if (!space) return false;
      const settle = () => (note ? space.resolveNoteConflict(path, note, choice, stamp) : space.resolveSyncConflict(path, choice, stamp));
      let how: string | null = null;
      try {
        // A sync that runs would write over her choice what it knew before: it is put away once that one has ended.
        for (how = settle(); how === 'busy'; how = settle()) {
          setChoosing(true);
          await new Promise((passed) => setTimeout(passed, POLL_MS));
        }
      } catch {
        // It is not there any more, or could not be written: nothing was chosen for her.
      }
      setChoosing(false);
      readState();
      // The text changed since she was shown it: the sheet shows what there is now.
      if (how !== 'done') return false;
      reload();
      schedule.current?.ask('choice');
      return true;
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
      choosing,
      sheetOpen,
      openSheet: () => setSheetOpen(true),
      closeSheet: () => setSheetOpen(false),
    }),
    [state, running, progress, line, problem, firstCopy, now, resolve, choosing, sheetOpen],
  );
  return <Context.Provider value={value}>{children}</Context.Provider>;
}
