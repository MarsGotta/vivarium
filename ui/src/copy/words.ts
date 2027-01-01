// The words of the open work that the interface's sentences are made of (P28): the singular, plural and gender of its levels,
// and what the species calls the things a kind of writing names its own way. A copy string writes `{=unit}`, `{=Units}` or
// `[=unit:este|esta]` and `say` puts the word, so no sentence of the app names a kind of writing by itself.
//
// This file is where the words of a long form narrative are kept: a work with no `species.md` reads them, as it always did.
// The phone reads it as it is, so it knows nothing of Angular: the Mac puts its own cell under it (`state/writing/words.ts`).
import type { Gender } from '../engine/bindings';

export interface Word {
  readonly one: string;
  readonly many: string;
  readonly gender: Gender;
}

/** `unit` holds the text, `over` groups it, `top` is the outermost level; `reading` is the first one of «Revisar»; the rest are the species' own. */
export type WordName = 'unit' | 'over' | 'top' | 'scene' | 'story' | 'season' | 'person' | 'canon' | 'jump' | 'reading';
export type Words = Readonly<Record<WordName, Word>>;

const word = (one: string, many: string, gender: Gender): Word => ({ one, many, gender });

/** What a long form narrative calls them. */
const NARRATIVE: Words = {
  unit: word('parte', 'partes', 'feminine'),
  over: word('capítulo', 'capítulos', 'masculine'),
  top: word('episodio', 'episodios', 'masculine'),
  scene: word('escena', 'escenas', 'feminine'),
  story: word('historia', 'historias', 'feminine'),
  season: word('temporada', 'temporadas', 'feminine'),
  person: word('personaje', 'personajes', 'masculine'),
  canon: word('canon', 'canon', 'masculine'),
  jump: word('cambio de escena', 'cambios de escena', 'masculine'),
  reading: word('historia', 'historias', 'feminine'),
};

/** «Las palabras de base» (P28): what any other work reads. */
const BASE: Words = {
  unit: word('texto', 'textos', 'masculine'),
  over: word('texto', 'textos', 'masculine'),
  top: word('texto', 'textos', 'masculine'),
  scene: word('pasaje', 'pasajes', 'masculine'),
  story: word('obra', 'obras', 'feminine'),
  season: word('obra', 'obras', 'feminine'),
  person: word('raíz', 'raíces', 'feminine'),
  canon: word('material', 'materiales', 'masculine'),
  jump: word('salto', 'saltos', 'masculine'),
  reading: word('contenido', 'contenidos', 'masculine'),
};

/** Where the words of the open work are kept. */
export interface WordsCell {
  get(): Words;
  set(words: Words): void;
}

function plainCell(first: Words): WordsCell {
  let kept = first;
  return { get: () => kept, set: (words) => { kept = words; } };
}

let cell = plainCell(NARRATIVE);

/** Keeps the words in a cell of the interface's own, so that what a screen has already drawn is drawn again when they change. */
export function keepWordsIn(make: (first: Words) => WordsCell): void {
  cell = make(cell.get());
}

/** The level of a work, as its species names it. */
export interface LevelName {
  readonly singular: string;
  readonly plural: string;
  readonly gender: string;
}

const named = ({ singular, plural, gender }: LevelName): Word =>
  word(singular.toLocaleLowerCase('es'), plural.toLocaleLowerCase('es'), gender === 'feminine' ? 'feminine' : 'masculine');

/**
 * The words of the work that is open: `levels` from the outside in, or none for a work with no `species.md`, which reads as
 * it always did.
 */
export function speak(species: { readonly narrative: boolean; readonly shortTexts: boolean } | null, levels: readonly LevelName[]): void {
  const plain = species?.shortTexts ? { ...BASE, reading: NARRATIVE.reading } : BASE;
  const base = !species || species.narrative ? NARRATIVE : plain;
  const [first] = levels;
  const unit = levels.at(-1);
  if (!first || !unit) cell.set(base);
  else cell.set({ ...base, unit: named(unit), over: named(levels.at(-2) ?? unit), top: named(first) });
}

/** A phrase of «Las palabras de base» (P28): a long form narrative says it of people, any other work of things. */
export const either = (narrative: string, base: string): string => (cell.get().person.one === NARRATIVE.person.one ? narrative : base);

const capitalized = (text: string): string => text.charAt(0).toLocaleUpperCase('es') + text.slice(1);

function nounOf(words: Words, key: string): string | null {
  const lower = key.toLowerCase();
  const many = !(lower in words) && lower.endsWith('s');
  const found = words[(many ? lower.slice(0, -1) : lower) as WordName] as Word | undefined;
  if (!found) return null;
  const noun = many ? found.many : found.one;
  return key === lower ? noun : capitalized(noun);
}

/** A sentence with the words of the open work. Other `{placeholders}` are left for `fill`. */
export function say(pattern: string): string {
  const words = cell.get();
  return pattern
    .replace(/\[=(\w+):([^|\]]*)\|([^\]]*)\]/g, (whole, key: string, masculine: string, feminine: string) => {
      const found = words[key as WordName] as Word | undefined;
      return found ? (found.gender === 'feminine' ? feminine : masculine) : whole;
    })
    .replace(/\{=(\w+)\}/g, (whole, key: string) => nounOf(words, key) ?? whole);
}
