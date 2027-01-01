// The reads of the Raíces screens, taken from the open space once for each thing they ask for.
import type { RootCatalogue } from '@engine/bindings';

import { attempt, readCatalogue } from '../../space/roots-reads';
import { useReads } from '../../space/use-reads';
import { useSpace } from '../../space/space-context';
import { useEngine } from '../../space/use-fresh';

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
