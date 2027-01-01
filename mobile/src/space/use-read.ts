// A read through the bridge, made after the screen has painted so that a heavy one (the index) never holds the first frame.
import { useCallback, useEffect, useEffectEvent, useState } from 'react';

import { useKept } from '../platform/use-remade';
import { useFresh } from './use-fresh';

export interface Read<T> {
  readonly value: T | null;
  readonly failed: boolean;
  readonly reload: () => void;
}

/** `read` answers `undefined` while there is nothing to read yet, and what was read before stays. */
export function useRead<T>(read: () => T | undefined, deps: readonly unknown[]): Read<T> {
  const [state, setState] = useState<{ value: T | null; failed: boolean }>({ value: null, failed: false });
  const [tick, setTick] = useState(0);
  const fresh = useFresh();
  const turn = useKept(() => ({}), [...deps, ...fresh, tick]);
  // The read of the drawing that asked for it: the caller names what it depends on, and only that reads again.
  const asked = useEffectEvent(() => read);
  useEffect(() => {
    const made = asked();
    const handle = setTimeout(() => {
      try {
        const value = made();
        if (value !== undefined) setState({ value, failed: false });
      } catch {
        setState({ value: null, failed: true });
      }
    }, 0);
    return () => clearTimeout(handle);
  }, [turn]);
  const reload = useCallback(() => setTick((value) => value + 1), []);
  return { value: state.value, failed: state.failed, reload };
}
