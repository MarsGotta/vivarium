// Plain TypeScript, no framework: what the metrics work out from what the index counted.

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
