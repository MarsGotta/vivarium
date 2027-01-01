import { es } from '../../copy/es';
import { level, type LevelDraft } from './level-form';

export type Division = 'solo' | 'chapters' | 'blocks' | 'sections' | 'own';

export const DIVISIONS: readonly Division[] = ['solo', 'chapters', 'blocks', 'sections', 'own'];

/** The levels each division starts with (NuevaObra); «Con mis palabras» waits for hers. */
export function divisionLevels(division: Division): LevelDraft[] {
  const names = es.divisions.preset;
  const made = ([singular, plural]: readonly [string, string], gender = 'masculine'): LevelDraft => level(singular, plural, gender);
  switch (division) {
    case 'solo':
      return [made(names.text)];
    case 'chapters':
      return [made(names.chapter)];
    case 'blocks':
      return [made(names.block), made(names.topic)];
    case 'sections':
      return [made(names.section, 'feminine'), made(names.poem)];
    default:
      return [level()];
  }
}
