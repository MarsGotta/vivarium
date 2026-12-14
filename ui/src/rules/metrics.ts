// Plain TypeScript, no framework: the cards of the roots metrics, worked out from what the index counted.
import { es, fill } from '../copy/es';
import type { GroupSpan, RootMetrics, RootPair } from '../engine/bindings';

/** How many grouping branches in a row a root has to miss to be listed as one that has not been seen for a while. */
export const DORMANT_AFTER = 3;

export interface Dormant {
  readonly root: RootMetrics;
  readonly missed: number;
}

/** The roots that were named before and not in the latest `DORMANT_AFTER` grouping branches, the longest away first. */
export function dormantRoots(rows: readonly RootMetrics[], after = DORMANT_AFTER): Dormant[] {
  return rows
    .flatMap((root) => {
      let missed = 0;
      while (missed < root.presence.length && root.presence[root.presence.length - 1 - missed] === 'absent') missed += 1;
      const seenBefore = root.presence.slice(0, root.presence.length - missed).some((presence) => presence !== 'absent');
      return missed >= after && seenBefore ? [{ root, missed }] : [];
    })
    .sort((a, b) => b.missed - a.missed || a.root.name.localeCompare(b.root.name, 'es'))
    .slice(0, 4);
}

/** "Nora e Iris": the conjunction becomes «e» before a word that starts with the sound «i». */
export function pairName(pair: RootPair): string {
  const second = pair.secondName.trim().toLocaleLowerCase('es').normalize('NFD').replace(/[\u0300-\u036f]/g, '');
  const sound = /^(i|hi)(?![aeouy])/.test(second);
  return `${pair.firstName} ${sound ? 'e' : 'y'} ${pair.secondName}`;
}

const FLAT_NUMBERS = ['Siete', 'Ocho', 'Nueve', 'Diez', 'Once', 'Doce'];

/** «Siete frases seguidas»: the first few counts are spelled out, as the canvas writes the first one. */
export function sentenceCount(count: number): string {
  return FLAT_NUMBERS[count - 7] ?? String(count);
}

/** A word as the crutch counter compares it: case and accents do not matter. */
function plain(word: string): string {
  return word.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLocaleLowerCase('es');
}

export interface Counted {
  readonly word: string;
  readonly count: number;
}

/** What a part repeats: the author's crutch words first, then the most repeated words, at most `limit` in all. */
export function repeated(crutch: readonly Counted[], repeats: readonly Counted[], limit = 3): Counted[] {
  const tracked = new Set(crutch.map(({ word }) => plain(word)));
  return [...crutch, ...repeats.filter(({ word }) => !tracked.has(plain(word)))].slice(0, Math.max(limit, crutch.length));
}

/** Where in the part a flat stretch sits, for the row's note: «Un tramo plano al principio». */
export function flatNote(flat: readonly { first: number; last: number }[], paragraphs: number): string | null {
  if (flat.length === 0) return null;
  if (flat.length > 1) return es.metrics.flatMany;
  const [only] = flat;
  const third = paragraphs / 3;
  if (only.first <= third) return es.metrics.flatStart;
  return only.last > paragraphs - third ? es.metrics.flatEnd : es.metrics.flatMiddle;
}

/** «Capítulos 1 a 14 (Ep. 1 a 3)», or «Episodio 3» for one: the groups by the numbers of the first and the last, and what they sit in. */
export function groupSpanLabel(groups: string, span: GroupSpan): string {
  const copy = es.metrics;
  const named = span.first === span.last
    ? fill(copy.groupOne, { group: span.label, number: span.first })
    : fill(copy.groupSpan, { groups, first: span.first, last: span.last });
  if (!span.within) return named;
  return span.withinLast
    ? fill(copy.groupWithinSpan, { span: named, within: span.within, last: span.withinLast })
    : fill(copy.groupWithin, { span: named, within: span.within });
}
