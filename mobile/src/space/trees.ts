// Which of the trees of the space she works on, and which one she is in.
import type { WorkSummary } from '../platform/payload';

/** The trees she works on: those whose folder is there and that she has not put away. */
export function liveTrees(works: readonly WorkSummary[]): WorkSummary[] {
  return works.filter((work) => !work.missing && !work.archived);
}

/**
 * The tree in progress: the one where she wrote last, by the time of the last save of its files; the last one listed when
 * two were saved in the same second (a space just put on the device); else the first. A tree she put away is never it.
 */
export function treeInProgress(works: readonly WorkSummary[]): WorkSummary | null {
  const live = liveTrees(works);
  const latest = live.filter((work) => work.followed).reduce<WorkSummary | null>(
    (best, work) => ((work.followed?.at ?? 0) >= (best?.followed?.at ?? -1) ? work : best),
    null,
  );
  return latest ?? live[0] ?? null;
}
