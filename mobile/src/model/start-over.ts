// «Empezar con otro espacio», in words: what is only on this device, as the engine says it (`Leaving`, crates/engine).
import { startOver as words } from './copy';
import { conflictName, fill, type Names } from './sync';

export interface Leaving {
  readonly files: readonly string[];
  readonly versions: number;
  readonly requests: number;
  readonly drafts: number;
  readonly records: number;
  readonly stamp: string;
}

export const parseLeaving = (json: string): Leaving => JSON.parse(json) as Leaving;

/** The most names the sheet draws; the rest is said by its number. */
const NAMES = 6;

const counted = (count: number, text: { readonly one: string; readonly many: string }): string[] =>
  count === 0 ? [] : [count === 1 ? text.one : fill(text.many, { count })];

/** What would be lost, a line each: the texts by their names, then the rest by its number. Empty when the Mac has it all. */
export function lostLines(leaving: Leaving, names: Names): readonly string[] {
  const texts = [...new Set(leaving.files)].map((path) => (path ? conflictName(path, names) : words.everything));
  const more = texts.length - NAMES;
  return [
    ...(more > 1 ? texts.slice(0, NAMES) : texts).map((name) => `«${name}»`),
    ...(more > 1 ? [fill(words.more, { count: more })] : []),
    ...counted(leaving.versions, words.versions),
    ...counted(leaving.requests, words.requests),
    ...counted(leaving.drafts, words.drafts),
    ...counted(leaving.records, words.records),
  ];
}
