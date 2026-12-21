// The author space open on this device, read through the bridge: the library's payload, each tree and where she stands in it.
import { createContext, useCallback, useContext, useMemo, useState, type ReactNode } from 'react';
import { Space } from 'vivarium-bridge';

import { treeInProgress } from '../model/library';
import type { WorkSummary } from '../model/payload';
import { readSpace, type Reading } from '../model/reading';
import { prepareSpace } from './space';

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
}

const Context = createContext<SpaceState>({ space: null, reading: null, failure: null, current: null, choose: () => undefined, reload: () => undefined });

export function SpaceProvider({ children }: { children: ReactNode }) {
  const [chosen, setChosen] = useState<string | null>(null);
  const [round, setRound] = useState(0);
  const opened = useMemo<{ space: SpaceHandle | null; failure: string | null }>(() => {
    try {
      return { space: Space.open(prepareSpace()), failure: null };
    } catch (error) {
      return { space: null, failure: String(error) };
    }
  }, []);
  const reload = useCallback(() => setRound((n) => n + 1), []);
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
    return { ...loaded, current, choose: setChosen, reload };
  }, [loaded, chosen, reload]);
  return <Context.Provider value={state}>{children}</Context.Provider>;
}

export function useSpace(): SpaceState {
  return useContext(Context);
}
