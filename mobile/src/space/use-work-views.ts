// What the tree she is in has to show in «Vistas», which the Árbol, the Material and the search each say something of.
import type { WorkViews } from '@engine/bindings';

import { attempt } from './roots-reads';
import { useSpace } from './space-context';
import { useEngine } from './use-fresh';
import { useReads } from './use-reads';

/** Null with no tree, or when it cannot be read. */
export function useWorkViews(): { views: WorkViews | null; work: string | null } {
  const reads = useReads();
  const { current } = useSpace();
  const work = current?.id ?? null;
  const views = useEngine(() => (reads && work ? attempt(() => JSON.parse(reads.workViews(work)) as WorkViews) : null), [reads, work]);
  return { views, work };
}
