// The author space open on this device, read through the bridge: the library's payload, each tree and where she stands in it.
import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { AppState } from 'react-native';
import { Space } from 'vivarium-bridge';

import { today } from '../model/clock';
import { treeInProgress } from '../model/library';
import type { WorkSummary } from '../model/payload';
import { readSpace, type Reading } from '../model/reading';
import { prepareSpace } from './space';
import { watchWrites } from './space-writes';
import { notifySaved, onSaved } from './sync-events';

/** What `Space.open` returns: the bridge's handle on an open author space. */
type SpaceHandle = ReturnType<typeof Space.open>;

interface SpaceState {
  /** The space itself, for what a screen reads one document at a time (the editor's text). */
  readonly space: SpaceHandle | null;
  readonly reading: Reading | null;
  readonly failure: string | null;
  /** The tree she is in: the one she chose, or the one in progress. */
  readonly current: WorkSummary | null;
  readonly choose: (workId: string) => void;
  /** Reads the space again, after files came from the Mac or a text was chosen. */
  readonly reload: () => void;
  /** Reads it again only if she saved in the editor since the last read: what a change of screen asks. */
  readonly freshen?: () => void;
}

const Context = createContext<SpaceState>({ space: null, reading: null, failure: null, current: null, choose: () => undefined, reload: () => undefined });

/** How often the clock is asked whether it is another day. */
const DAY_POLL_MS = 30_000;

/** Calls `reload` when the app comes to the front and when her calendar turns to another day. */
function useNewDay(reload: () => void): void {
  useEffect(() => {
    let day = today();
    const subscription = AppState.addEventListener('change', (next) => {
      if (next !== 'active') return;
      day = today();
      reload();
    });
    const timer = setInterval(() => {
      if (today() === day) return;
      day = today();
      reload();
    }, DAY_POLL_MS);
    return () => {
      subscription.remove();
      clearInterval(timer);
    };
  }, [reload]);
}

export function SpaceProvider({ children }: { children: ReactNode }) {
  const [chosen, setChosen] = useState<string | null>(null);
  const [round, setRound] = useState(0);
  const reload = useCallback(() => setRound((n) => n + 1), []);
  const opened = useMemo<{ space: SpaceHandle | null; failure: string | null }>(() => {
    try {
      // Every write of hers, whichever screen makes it, asks for a sync and reads the space again.
      const space = watchWrites(Space.open(prepareSpace()), () => {
        notifySaved();
        reload();
      });
      return { space, failure: null };
    } catch (error) {
      return { space: null, failure: String(error) };
    }
  }, [reload]);
  useNewDay(reload);
  // A save of the editor is not read again while she types: the next change of screen does it.
  const stale = useRef(false);
  useEffect(() => onSaved(() => void (stale.current = true)), []);
  const freshen = useCallback(() => {
    if (!stale.current) return;
    stale.current = false;
    reload();
  }, [reload]);
  const loaded = useMemo<{ space: SpaceHandle | null; reading: Reading | null; failure: string | null }>(() => {
    if (!opened.space) return { ...opened, reading: null };
    try {
      return { space: opened.space, reading: readSpace(opened.space), failure: null };
    } catch (error) {
      return { space: opened.space, reading: null, failure: String(error) };
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [opened, round]);
  const state = useMemo<SpaceState>(() => {
    const works = loaded.reading?.works ?? [];
    const current = works.find((work) => work.id === chosen) ?? treeInProgress(works);
    return { ...loaded, current, choose: setChosen, reload, freshen };
  }, [loaded, chosen, reload, freshen]);
  return <Context.Provider value={state}>{children}</Context.Provider>;
}

export function useSpace(): SpaceState {
  return useContext(Context);
}
