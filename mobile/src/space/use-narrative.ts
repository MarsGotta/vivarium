// Whether a work is a narrative, by the Mac's rule: a species of its own that is not the long form is not one. And whether its texts
// are told by somebody.
import type { SpeciesView } from '@engine/bindings';

import { useSpace } from './space-context';

export function useNarrative(work: string): boolean {
  const { space } = useSpace();
  try {
    const species = space && work ? (JSON.parse(space.species(work)) as SpeciesView) : null;
    return species?.narrative ?? true;
  } catch {
    return true;
  }
}

/** Whether a text of the work has somebody who tells it, by the Mac's rule: a poem has none to choose. */
export function useTold(work: string): boolean {
  const narrative = useNarrative(work);
  const { reading } = useSpace();
  return narrative && reading?.views[work]?.pointOfView !== false;
}
