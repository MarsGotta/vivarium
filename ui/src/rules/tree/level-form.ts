// The names of the levels as the author types them (P28, E150): the plural and «el» or «la» Vivarium proposes, the
// names that are taken, and the three sentences that show how they will read.
import type { SpeciesLevel } from '../../engine/bindings';

/** A level being written; `proposed` while its plural and its «el» or «la» are still Vivarium's. */
export interface LevelDraft extends SpeciesLevel {
  readonly proposed: boolean;
}

export const LEVEL_LIMIT = 3;

const fold = (word: string): string => word.trim().normalize('NFD').replace(/\p{M}/gu, '').toLocaleLowerCase('es');

const STRESSED: Readonly<Record<string, string>> = { á: 'a', é: 'e', í: 'i', ó: 'o', ú: 'u' };

function many(word: string): string {
  const accented = /([áéíóú])([ns])$/i.exec(word);
  if (accented) return `${word.slice(0, -2)}${STRESSED[accented[1]?.toLowerCase() ?? ''] ?? ''}${accented[2] ?? ''}es`;
  if (/z$/i.test(word)) return `${word.slice(0, -1)}ces`;
  if (/s$/i.test(word)) return word;
  return /[aeiouáéó]$/i.test(word) ? `${word}s` : `${word}es`;
}

/** «Lección» to «Lecciones», «Tema» to «Temas»; a name of several words changes its first one. */
export function pluralOf(singular: string): string {
  const [first = '', ...rest] = singular.trim().split(/\s+/);
  return first ? [many(first), ...rest].join(' ') : '';
}

const MASCULINE = ['dia', 'mapa', 'tema', 'poema', 'problema', 'programa', 'sistema', 'esquema', 'idioma'];

export function genderOf(singular: string): 'masculine' | 'feminine' {
  const [first = ''] = fold(singular).split(/\s+/);
  if (MASCULINE.includes(first)) return 'masculine';
  return /(a|cion|cio|sion|sio|dad|tad|tud|umbre)$/.test(first) && !/[^sc]io$/.test(first) ? 'feminine' : 'masculine';
}

export function level(singular = '', plural = '', gender = 'masculine', numbered = true): LevelDraft {
  return { id: '', singular, plural, gender, numbered, proposed: singular === '' };
}

/** The level as it is once its name is typed. */
export function named(draft: LevelDraft, singular: string): LevelDraft {
  if (!draft.proposed) return { ...draft, singular };
  return { ...draft, singular, plural: pluralOf(singular), gender: singular.trim() ? genderOf(singular) : 'masculine' };
}

/** The first name two levels share, whatever its capitals and accents. */
export function repeated(levels: readonly SpeciesLevel[]): string | null {
  const names = levels.map((one) => fold(one.singular));
  const again = levels.find((one, at) => names[at] !== '' && names.indexOf(names[at] ?? '') !== at);
  return again?.singular.trim() ?? null;
}

export function complete(levels: readonly SpeciesLevel[]): boolean {
  return levels.every((one) => one.singular.trim() !== '') && repeated(levels) === null;
}
