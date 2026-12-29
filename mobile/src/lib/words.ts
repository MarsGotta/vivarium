// The words of the open work (P28): the copy shared with the desktop says «tema» or «bloque» once it has heard the levels.
import { speak } from '@ui/copy/words';
import { chainOf } from '@ui/rules/level-words';
import type { SpeciesView } from '@engine/bindings';
import type { WorkView } from '../model/payload';

interface SpeciesReads {
  species(workId: string): string;
}

/** Tells the copy what the work calls its levels; a work with no `species.md` reads as it always did. */
export function hearWork(space: SpeciesReads | null, workId: string | null, view: WorkView | undefined): void {
  const species = space && workId ? speciesOf(space, workId) : null;
  if (species?.own) speak(species.id, chainOf(species.levels, view?.types ?? []));
  else speak(null, []);
}

export function speciesOf(space: SpeciesReads, workId: string): SpeciesView | null {
  try {
    return JSON.parse(space.species(workId)) as SpeciesView;
  } catch {
    return null;
  }
}
