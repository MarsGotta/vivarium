// One rule for every screen that reads the engine: what it read may be old once the space was read again (after a sync, a change of
// hers, a new day or the app coming to the front) or once the screen had been left and is back. A read names these two among what it
// depends on, through `useRead` or `useEngine`. The screens stay mounted when she leaves them, and there they wait: what changed
// meanwhile is read once, as she comes back.
import { useFocusEffect } from 'expo-router';
import { useCallback, useRef, useState } from 'react';

import { useKept } from '../platform/use-remade';
import type { Reading } from './reading';
import { useSpace } from './space-context';

/** What changes when a read has to be made again. */
export function useFresh(): readonly [Reading | null, number] {
  const { reading } = useSpace();
  const [returns, setReturns] = useState(0);
  const first = useRef(true);
  const away = useRef(false);
  const seen = useRef(reading);
  useFocusEffect(
    useCallback(() => {
      away.current = false;
      if (first.current) first.current = false;
      else setReturns((count) => count + 1);
      return () => void (away.current = true);
    }, []),
  );
  if (!away.current) seen.current = reading;
  return [seen.current, returns];
}

/**
 * A read of the engine made while the screen draws, made again by the rule above. `deps` names what the read uses, and `again` what
 * else has it made again. What the read takes from what was read of the space it is handed, so that naming it does not read while
 * the screen waits.
 */
export function useEngine<T>(read: (reading: Reading | null) => T, deps: readonly unknown[], again: readonly unknown[] = []): T {
  const fresh = useFresh();
  return useKept(() => read(fresh[0]), [...deps, ...again, ...fresh]);
}
