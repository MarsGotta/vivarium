// What React's `useMemo` does not say: a value made again when something it never names changes, such as a count of what was
// written.
import { useRef } from 'react';

/** A value made while the screen draws, and made again when one of `when` changes. The linter looks at no list here: `useRemade` is
 * the one it checks. */
export function useKept<T>(make: () => T, when: readonly unknown[]): T {
  const held = useRef<{ readonly when: readonly unknown[]; readonly value: T } | null>(null);
  if (!held.current || held.current.when.length !== when.length || held.current.when.some((one, at) => !Object.is(one, when[at]))) held.current = { when, value: make() };
  return held.current.value;
}

/** `useMemo`, made again also when one of `again` changes: what the value depends on without naming it. */
export function useRemade<T>(make: () => T, deps: readonly unknown[], again: readonly unknown[]): T {
  return useKept(make, [...deps, ...again]);
}
