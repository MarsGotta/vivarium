// The search of the tree she is in, over every screen: the page, the magnifiers and the strip share one. It reads nothing of
// the space by itself: `search-provider.tsx` tells it which tree that is.
import { createContext, useContext, useSyncExternalStore } from 'react';
import type { SearchResult } from '@engine/bindings';

import type { SearchSession, SearchState } from '../model/search';

export const SearchContext = createContext<SearchSession | null>(null);

export function useSearchSession(): SearchSession | null {
  return useContext(SearchContext);
}

const never = () => () => undefined;

export function useSearch(): { session: SearchSession | null; state: SearchState | null } {
  const session = useContext(SearchContext);
  const state = useSyncExternalStore(session?.subscribe ?? never, () => session?.get() ?? null);
  return { session, state };
}

/** The result she opened, when `here` is its place. */
export function useTrip(here: (result: SearchResult) => boolean): SearchResult | null {
  const session = useContext(SearchContext);
  const trip = useSyncExternalStore(session?.subscribe ?? never, () => session?.get().trip ?? null);
  return trip && here(trip) ? trip : null;
}
