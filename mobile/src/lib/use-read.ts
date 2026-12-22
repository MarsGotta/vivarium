// A read through the bridge, made after the screen has painted so that a heavy one (the index) never holds the first frame.
import { useCallback, useEffect, useState } from 'react';

import { useFresh } from './use-fresh';

export interface Read<T> {
  readonly value: T | null;
  readonly failed: boolean;
  readonly reload: () => void;
}

export function useRead<T>(read: (() => T) | null, deps: readonly unknown[]): Read<T> {
  const [state, setState] = useState<{ value: T | null; failed: boolean }>({ value: null, failed: false });
  const [tick, setTick] = useState(0);
  const fresh = useFresh();
  useEffect(() => {
    if (!read) return undefined;
    const handle = setTimeout(() => {
      try {
        setState({ value: read(), failed: false });
      } catch {
        setState({ value: null, failed: true });
      }
    }, 0);
    return () => clearTimeout(handle);
    // `read` is rebuilt on every render; the caller names what it depends on.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [...deps, ...fresh, tick]);
  const reload = useCallback(() => setTick((value) => value + 1), []);
  return { value: state.value, failed: state.failed, reload };
}
