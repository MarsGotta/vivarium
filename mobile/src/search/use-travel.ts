// Opening a result, stepping to the one before or after, going back to the page and leaving the search: what the page, the
// strip and the detail share.
import { router } from 'expo-router';
import { useCallback } from 'react';
import type { SearchResult } from '@engine/bindings';

import { useSearchSession } from '../lib/search-context';

export function useTravel() {
  const session = useSearchSession();
  return {
    open: useCallback((result: SearchResult) => session?.openResult(result), [session]),
    back: useCallback(() => router.navigate('/buscar'), []),
    step: useCallback(
      async (delta: number) => {
        const next = await session?.step(delta);
        if (next) session?.openResult(next);
      },
      [session],
    ),
    leave: useCallback(() => session?.leave(), [session]),
  };
}
