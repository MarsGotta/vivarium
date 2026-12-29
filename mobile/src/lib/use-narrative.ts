// Whether a work is a narrative, by the Mac's rule: a species of its own that is not the long form is not one.
import type { SpeciesView } from '@engine/bindings';

import { useSpace } from './space-context';

export function useNarrative(work: string): boolean {
  const { space } = useSpace();
  try {
    const species = space && work ? (JSON.parse(space.species(work)) as SpeciesView) : null;
    return !species?.own || species.id === 'long-form-narrative';
  } catch {
    return true;
  }
}
