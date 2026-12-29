// The reads of the Raíces screens, taken from the open space once for each thing they ask for.
import type { RootCatalogue } from '@engine/bindings';

import { attempt, readCatalogue, type RootsReads } from '../model/roots-reads';
import { useSpace } from './space-context';
import { useEngine } from './use-fresh';

/** The space as the Raíces reads see it: the bridge's handle holds the methods the reads name. */
export function useReads(): RootsReads | null {
  const { space } = useSpace();
  return space as unknown as RootsReads | null;
}

/** The roots of the tree she is in. */
export function useCatalogue(): { catalogue: RootCatalogue | null; workId: string | null } {
  const reads = useReads();
  const { current } = useSpace();
  const workId = current?.id ?? null;
  return useEngine(() => {
    if (!reads || !workId) return { catalogue: null, workId };
    return { catalogue: attempt(() => readCatalogue(reads, workId)), workId };
  }, [reads, workId]);
}
