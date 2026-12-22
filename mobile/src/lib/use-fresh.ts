// One rule for every screen that reads the engine: what it read may be old once the space was read again (after a sync, a change of
// hers, a new day or the app coming to the front) or once the screen had been left and is back. A read names these two among what it
// depends on, through `useRead` or `useEngine`.
import { useFocusEffect } from 'expo-router';
import { useCallback, useMemo, useRef, useState } from 'react';

import { useSpace } from './space-context';

/** What changes when a read has to be made again. */
export function useFresh(): readonly [unknown, number] {
  const { reading } = useSpace();
  const [returns, setReturns] = useState(0);
  const first = useRef(true);
  useFocusEffect(
    useCallback(() => {
      if (first.current) first.current = false;
      else setReturns((count) => count + 1);
    }, []),
  );
  return [reading, returns];
}

/** A read of the engine made while the screen draws, made again by the rule above. */
export function useEngine<T>(read: () => T, deps: readonly unknown[]): T {
  const fresh = useFresh();
  // `read` is rebuilt on every render; the caller names what it depends on.
  // eslint-disable-next-line react-hooks/exhaustive-deps
  return useMemo(read, [...deps, ...fresh]);
}
