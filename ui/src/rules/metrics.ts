// Plain TypeScript, no framework: what the metrics work out from what the index counted.
import { es } from '../copy/es';
import type { RootMetrics } from '../engine/bindings';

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
export function pairName(first: string, second: string): string {
  const sounded = second.trim().toLocaleLowerCase('es').normalize('NFD').replace(/[\u0300-\u036f]/g, '');
  return `${first} ${/^(i|hi)(?![aeouy])/.test(sounded) ? 'e' : 'y'} ${second}`;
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
