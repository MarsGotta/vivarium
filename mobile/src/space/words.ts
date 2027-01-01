// The words of the open work (P28): the copy shared with the desktop says «tema» or «bloque» once it has heard the levels.
import { es, fill } from '@ui/copy/es';
import { speak } from '@ui/copy/words';
import type { PartWords } from '@ui/rules/story/metrics-board';
import { chainOf } from '@ui/rules/tree/level-words';
import type { SpeciesView } from '@engine/bindings';
import type { WorkView } from '../platform/payload';

interface SpeciesReads {
  species(workId: string): string;
}

/** Tells the copy what the work calls its levels; a work with no `species.md` reads as it always did. */
export function hearWork(space: SpeciesReads | null, workId: string | null, view: WorkView | undefined): void {
  const species = space && workId ? speciesOf(space, workId) : null;
  if (species?.own) speak(species, chainOf(species.levels, view?.types ?? []));
  else speak(null, []);
}

export function speciesOf(space: SpeciesReads, workId: string): SpeciesView | null {
  try {
    return JSON.parse(space.species(workId)) as SpeciesView;
  } catch {
    return null;
  }
}

/** «Otra parte», the way to the list of parts. */
export const anotherPart = (words: PartWords): string => fill(es.board.touch.another[words.gender], { noun: words.noun });
