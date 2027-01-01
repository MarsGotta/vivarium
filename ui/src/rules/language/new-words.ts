// Plain TypeScript, no framework: which words of a text were not in it before.

/** A stretch of a paragraph's text, in its own characters. */
export interface Stretch {
  /** The paragraph, by its place among those of the text. */
  readonly at: number;
  readonly from: number;
  readonly to: number;
}

const wordCharacter = /[\p{L}\p{N}_]/u;

/** The stretch of `after` that `before` does not say, by whole words; null when words were only taken away. */
export function newStretch(before: string, after: string): { from: number; to: number } | null {
  const most = Math.min(before.length, after.length);
  let from = 0;
  while (from < most && before[from] === after[from]) from += 1;
  let same = 0;
  while (same < most - from && before[before.length - 1 - same] === after[after.length - 1 - same]) same += 1;
  let to = after.length - same;
  if (from >= to) return null;
  const inWord = (at: number): boolean => at > 0 && at < after.length && wordCharacter.test(after[at - 1] ?? '') && wordCharacter.test(after[at] ?? '');
  while (inWord(from)) from -= 1;
  while (inWord(to)) to += 1;
  return { from, to };
}

/** The words of each paragraph of `after` that `before` does not say. A paragraph that changed is read beside the one it stands for. */
export function newWords(before: readonly string[], after: readonly string[]): Stretch[] {
  const left = new Map<string, number>();
  for (const text of before) left.set(text, (left.get(text) ?? 0) + 1);
  const fresh = after.flatMap((text, at) => {
    const count = left.get(text) ?? 0;
    left.set(text, count - 1);
    return count > 0 ? [] : [at];
  });
  const kept = new Set(after);
  const gone = before.filter((text) => !kept.has(text));
  return fresh.flatMap((at) => {
    const text = after[at] ?? '';
    const from = closest(gone, text);
    const stretch = newStretch(from ?? '', text);
    return stretch ? [{ at, ...stretch }] : [];
  });
}

/** The paragraph that is gone which `text` was made from: the one that shares most of its start and its end, when it shares enough. */
function closest(gone: readonly string[], text: string): string | null {
  let best: string | null = null;
  let most = 0;
  for (const one of gone) {
    const stretch = newStretch(one, text);
    const shared = stretch ? text.length - (stretch.to - stretch.from) : text.length;
    if (shared > most && shared * 3 >= Math.min(one.length, text.length)) [best, most] = [one, shared];
  }
  return best;
}
