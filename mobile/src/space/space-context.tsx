// The author space open on this device, read through the bridge: the library's payload, each tree and where she stands in it.
import { createContext, Fragment, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { AppState } from 'react-native';
import { Space, zoneAt } from 'vivarium-bridge';

import { readZoneFrom } from '@ui/rules/time';
import { today } from '../platform/clock';
import { treeInProgress } from './trees';
import type { WorkSummary } from '../platform/payload';
import { changed, readSpace, type Kept, type Reading } from './reading';
import { knowWorks, noticed, openRecord, watchFailures } from '../platform/record';
import { prepareDeviceFolder, prepareSpace } from './space';
import { watchWrites } from './space-writes';
import { hearWork } from './words';
import { notifySaved, onSaved } from './sync-events';
import { useRemade } from '../platform/use-remade';

openRecord(prepareDeviceFolder);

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
  /** Reads every work again, after a text was chosen or the day changed. What she writes and what comes from the Mac are read again by
   * themselves. */
  readonly reload: () => void;
  /** How much had come from the Mac and from the copy in the cloud, by the engine's count, when every work was last read. */
  readonly arrivals?: number;
  /** Reads it again only if she saved in the editor since the last read: what a change of screen asks. */
  readonly freshen?: () => void;
  /** Takes the space off this device by `spend`, which says how it ended; once `done`, an empty one is opened and every screen begins
   * again on it. */
  readonly renew: <Ended extends string>(spend: () => Ended) => Ended;
}

const Context = createContext<SpaceState>({ space: null, reading: null, failure: null, current: null, choose: () => undefined, reload: () => undefined, renew: (spend) => spend() });

/** The device's zone, asked each time: JavaScript would keep the one the app was opened in, and she travels with it open. */
readZoneFrom((seconds) => zoneAt(Math.max(0, Math.floor(seconds))));

/** How the app and her text look on this device, which another space does not change. */
interface Look {
  readonly appearance: string;
  readonly text: string;
}

function lookOf(space: SpaceHandle): Look | null {
  try {
    return { appearance: JSON.parse(space.appearance(undefined)) as string, text: space.textSettings(undefined) };
  } catch {
    return null;
  }
}

function keepLook(space: SpaceHandle, look: Look): void {
  try {
    space.appearance(look.appearance);
    space.textSettings(look.text);
  } catch {
    // It looks as a new one does.
  }
}

/** The last searches are kept on this device, outside the space. Without the folder they last as long as the app is open. */
function keepDeviceFiles(space: SpaceHandle): void {
  try {
    space.keepDeviceFilesIn(prepareDeviceFolder());
  } catch {
    // Nothing else depends on it.
  }
}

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
  const again = useCallback(() => setRound((n) => n + 1), []);
  const [arrivals, setArrivals] = useState(0);
  // Which of the spaces this launch has opened is open: one more each time she starts over.
  const [life, setLife] = useState(0);
  const look = useRef<Look | null>(null);
  const opened = useRemade<{ space: SpaceHandle | null; kept: Kept; reload: () => void; failure: string | null }>(() => {
    const kept: Kept = new Map();
    let space: SpaceHandle | null = null;
    const reload = () => {
      kept.clear();
      setArrivals(Number(space?.arrivals?.() ?? 0));
      again();
    };
    try {
      // Every write of hers, whichever screen makes it, asks for a sync and reads the work it was in again.
      space = watchWrites(
        watchFailures(noticed('open', [], () => Space.open(prepareSpace()))),
        (given) => {
          changed(kept, given);
          notifySaved();
          again();
        },
        // Whichever call synced: the sync's own, or a request that needed one first.
        reload,
      );
      keepDeviceFiles(space);
      if (look.current) keepLook(space, look.current);
      look.current = null;
      return { space, kept, reload, failure: null };
    } catch (error) {
      return { space: null, kept, reload, failure: String(error) };
    }
  }, [again], [life]);
  const { kept, reload } = opened;
  const renew = useCallback(
    <Ended extends string>(spend: () => Ended): Ended => {
      const seen = opened.space ? lookOf(opened.space) : null;
      const ended = spend();
      if (ended !== 'done') return ended;
      look.current = seen;
      setChosen(null);
      setArrivals(0);
      setLife((n) => n + 1);
      return ended;
    },
    [opened],
  );
  useNewDay(reload);
  // A save of the editor is not read again while she types: the next change of screen does it.
  useEffect(() => onSaved((work) => void (work !== undefined && changed(kept, [work]))), [kept]);
  const freshen = useCallback(() => {
    if ([...kept.values()].includes(null)) again();
  }, [kept, again]);
  const loaded = useRemade<{ space: SpaceHandle | null; reading: Reading | null; failure: string | null }>(() => {
    if (!opened.space) return { space: null, reading: null, failure: opened.failure };
    try {
      const reading = readSpace(opened.space, opened.kept);
      knowWorks(reading.works.map((work) => work.id));
      return { space: opened.space, reading, failure: null };
    } catch (error) {
      return { space: opened.space, reading: null, failure: String(error) };
    }
  }, [opened], [round]);
  const state = useMemo<SpaceState>(() => {
    const works = loaded.reading?.works ?? [];
    const current = works.find((work) => work.id === chosen && !work.archived) ?? treeInProgress(works);
    // Heard before any screen draws with it.
    hearWork(loaded.space, current?.id ?? null, current ? loaded.reading?.views?.[current.id] : undefined);
    return { ...loaded, current, choose: setChosen, reload, arrivals, freshen, renew };
  }, [loaded, chosen, reload, arrivals, freshen, renew]);
  return (
    <Context.Provider value={state}>
      {/* Nothing a screen or the sync remembers of one space is carried to the next. */}
      <Fragment key={life}>{children}</Fragment>
    </Context.Provider>
  );
}

export function useSpace(): SpaceState {
  return useContext(Context);
}
