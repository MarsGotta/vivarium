// Runs the copy (P25): the engine starts its turns when a space opens and catches up when the app comes back to the front, as it does
// before it leaves (`leaving.ts`), and the screens learn of what happens by asking.
import type { CloudStatus, GithubSignIn } from '@engine/bindings';
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { AppState } from 'react-native';

import { NO_COPY } from './cloud-model';
import { type Came, CloudClock, CloudContext, deviceKind } from './cloud-context';
import { phoneKeys } from './cloud-keys';
import { prepareDeviceFolder } from '../../space/space';
import { useSpace } from '../../space/space-context';
import { leftToQuiet } from '../../platform/typing';

/** How long after her last key what arrived is read, so that it never moves what she is writing. */
const QUIET_MS = 3_000;
/** How often the copy is asked about: more often while something of it is going on. */
export const BUSY_POLL_MS = 1_000;
export const IDLE_POLL_MS = 5_000;

function parsed<T>(json: () => string | undefined, otherwise: T): T {
  try {
    const text = json();
    return text ? (JSON.parse(text) as T) : otherwise;
  } catch {
    return otherwise;
  }
}

/** What there was, when the engine says the same again: a look that finds nothing new draws nothing. */
const unlessNew = <T,>(next: T) => (was: T): T => (JSON.stringify(next) === JSON.stringify(was) ? was : next);

const minuteOf = (seconds: number): number => Math.floor(seconds / 60);

/** Reads the space again once she stops writing: what arrived never cuts in. */
function useReadLater(reload: () => void): () => void {
  const reading = useRef<ReturnType<typeof setTimeout> | null>(null);
  const readLater = useCallback(function read() {
    if (reading.current) clearTimeout(reading.current);
    const left = leftToQuiet(QUIET_MS);
    if (left <= 0) return reload();
    reading.current = setTimeout(read, left);
  }, [reload]);
  useEffect(() => () => void (reading.current && clearTimeout(reading.current)), []);
  return readLater;
}

type Space = ReturnType<typeof useSpace>['space'];

/** How the copy is, as last asked, and what arrived: `arrivals` is how much of it her screens have read. */
function useAsked(space: Space, reload: () => void, arrivals = 0) {
  const [status, setStatus] = useState<CloudStatus>(NO_COPY);
  const [github, setGithub] = useState<GithubSignIn>({ type: 'unavailable' });
  const [came, setCame] = useState<Came | null>(null);
  const [now, setNow] = useState(() => Date.now() / 1000);
  const read = useRef(arrivals);
  read.current = arrivals;
  const readLater = useReadLater(reload);
  const refresh = useCallback(async () => {
    if (!space?.cloudStatus) return;
    try {
      setStatus(unlessNew(JSON.parse(await space.cloudStatus()) as CloudStatus));
    } catch {
      return;
    }
    setGithub(unlessNew(parsed(() => space.githubSignIn(), { type: 'unavailable' } as GithubSignIn)));
    const time = Date.now() / 1000;
    setNow((was) => (minuteOf(time) === minuteOf(was) ? was : time));
    const news = parsed<Came | null>(() => space.cloudArrived(), null);
    if (news) setCame({ ...news, at: Date.now() });
    // What a sync with the Mac brought has been read already.
    if (Number(space.arrivals?.() ?? 0) !== read.current) readLater();
  }, [space, readLater]);
  return { status, github, came, now, refresh };
}

/** Starts the turns when a space opens, and catches up on the way back. */
function useTurns(space: Space, asked: ReturnType<typeof useAsked>) {
  const { refresh, status, github } = asked;
  useEffect(() => {
    if (!space?.startCloud) return undefined;
    try {
      space.startCloud(prepareDeviceFolder(), phoneKeys);
    } catch {
      // Without the copy she writes all the same.
      return undefined;
    }
    void refresh();
    const app = AppState.addEventListener('change', (next) => {
      if (next !== 'active') return;
      space.catchUpCloud();
      void refresh();
    });
    return () => app.remove();
  }, [space, refresh]);
  const busy = status.state.type === 'catchingUp' || github.type === 'waiting';
  useEffect(() => {
    if (!space?.startCloud) return undefined;
    const timer = setInterval(() => void refresh(), busy ? BUSY_POLL_MS : IDLE_POLL_MS);
    return () => clearInterval(timer);
  }, [space, busy, refresh]);
}

export function CloudProvider({ children }: { children: ReactNode }) {
  const { space, reload, arrivals } = useSpace();
  const asked = useAsked(space, reload, arrivals);
  useTurns(space, asked);
  const { status, github, came, now, refresh } = asked;
  const catchUp = useCallback(() => {
    // Her own press: a download she stopped goes on again.
    space?.resumeCloudDownload?.();
    space?.catchUpCloud();
    void refresh();
  }, [space, refresh]);
  const value = useMemo(() => ({ status, github, name: deviceKind(), came, refresh, catchUp }), [status, github, came, refresh, catchUp]);
  return (
    <CloudContext.Provider value={value}>
      <CloudClock.Provider value={now}>{children}</CloudClock.Provider>
    </CloudContext.Provider>
  );
}
