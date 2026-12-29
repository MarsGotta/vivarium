// Runs the copy (P25): the engine starts its turns when a space opens, catches up when the app comes back to the front and before it
// leaves, and the screens learn of what happens by asking.
import type { CloudStatus, GithubSignIn } from '@engine/bindings';
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { AppState } from 'react-native';

import { NO_COPY } from '../model/cloud';
import { type Came, CloudContext, deviceName } from './cloud-context';
import { phoneKeys } from './cloud-keys';
import { prepareDeviceFolder } from './space';
import { useSpace } from './space-context';
import { leftToQuiet } from './typing';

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

/** How the copy is, as last asked, and what arrived. */
function useAsked(space: Space, reload: () => void) {
  const [status, setStatus] = useState<CloudStatus>(NO_COPY);
  const [github, setGithub] = useState<GithubSignIn>({ type: 'unavailable' });
  const [came, setCame] = useState<Came | null>(null);
  const [now, setNow] = useState(() => Date.now() / 1000);
  const seen = useRef<bigint | undefined>(undefined);
  const readLater = useReadLater(reload);
  const refresh = useCallback(async () => {
    if (!space?.cloudStatus) return;
    try {
      setStatus(JSON.parse(await space.cloudStatus()) as CloudStatus);
    } catch {
      return;
    }
    setGithub(parsed(() => space.githubSignIn(), { type: 'unavailable' } as GithubSignIn));
    setNow(Date.now() / 1000);
    const news = parsed<Came | null>(() => space.cloudArrived(), null);
    if (news) setCame({ ...news, at: Date.now() });
    const count = space.arrivals?.();
    if (count === seen.current) return;
    const first = seen.current === undefined;
    seen.current = count;
    if (!first) readLater();
  }, [space, readLater]);
  return { status, github, came, now, refresh, seen };
}

/** Starts the turns when a space opens, and catches up on the way out and on the way back. */
function useTurns(space: Space, asked: ReturnType<typeof useAsked>) {
  const { refresh, seen, status, github } = asked;
  useEffect(() => {
    if (!space?.startCloud) return undefined;
    seen.current = space.arrivals?.();
    try {
      space.startCloud(prepareDeviceFolder(), phoneKeys);
    } catch {
      // Without the copy she writes all the same.
      return undefined;
    }
    void refresh();
    const app = AppState.addEventListener('change', (next) => {
      // Back to the front, and on the way out: what is saved goes while the system still gives the seconds.
      if (next === 'inactive') space.recordVersion?.();
      if (next === 'active' || next === 'inactive') space.catchUpCloud();
      if (next === 'active') void refresh();
    });
    return () => app.remove();
  }, [space, refresh, seen]);
  const busy = status.state.type === 'catchingUp' || github.type === 'waiting';
  useEffect(() => {
    if (!space?.startCloud) return undefined;
    const timer = setInterval(() => void refresh(), busy ? BUSY_POLL_MS : IDLE_POLL_MS);
    return () => clearInterval(timer);
  }, [space, busy, refresh]);
}

export function CloudProvider({ children }: { children: ReactNode }) {
  const { space, reload } = useSpace();
  const asked = useAsked(space, reload);
  useTurns(space, asked);
  const { status, github, came, now, refresh } = asked;
  const catchUp = useCallback(() => {
    // Her own press: a download she stopped goes on again.
    space?.resumeCloudDownload?.();
    space?.catchUpCloud();
    void refresh();
  }, [space, refresh]);
  const value = useMemo(() => ({ status, github, now, name: deviceName(), came, refresh, catchUp }), [status, github, now, came, refresh, catchUp]);
  return <CloudContext.Provider value={value}>{children}</CloudContext.Provider>;
}
