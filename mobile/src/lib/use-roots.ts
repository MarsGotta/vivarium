// The reads of the Raíces screens, taken from the open space once for each thing they ask for.
import type { CanonDocument, RootCatalogue } from '@engine/bindings';

import { attempt, readCanonDocuments, readCatalogue, type RootsReads } from '../model/roots-reads';
import { useSpace } from './space-context';
import { useEngine } from './use-fresh';

/** The space as the Raíces reads see it: the bridge's handle holds the methods the reads name. */
export function useReads(): RootsReads | null {
  const { space } = useSpace();
  return space as unknown as RootsReads | null;
}

/** The roots of the tree she is in, and the transcripts of its canon. */
export function useCatalogue(): { catalogue: RootCatalogue | null; canon: CanonDocument[]; workId: string | null } {
  const reads = useReads();
  const { current } = useSpace();
  const workId = current?.id ?? null;
  return useEngine(() => {
    if (!reads || !workId) return { catalogue: null, canon: [], workId };
    return { catalogue: attempt(() => readCatalogue(reads, workId)), canon: attempt(() => readCanonDocuments(reads, workId)) ?? [], workId };
  }, [reads, workId]);
}
