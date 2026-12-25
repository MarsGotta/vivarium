// Plain TypeScript, no framework: which of the checker's guesses can be written without asking word by word.

/** How many letters have to change to go from one word to the other. */
function distance(from: string, to: string): number {
  let row = Array.from({ length: to.length + 1 }, (_, index) => index);
  for (let i = 1; i <= from.length; i += 1) {
    const next = [i];
    for (let j = 1; j <= to.length; j += 1) {
      const swap = (row[j - 1] ?? 0) + (from[i - 1] === to[j - 1] ? 0 : 1);
      next.push(Math.min(swap, (row[j] ?? 0) + 1, (next[j - 1] ?? 0) + 1));
    }
    row = next;
  }
  return row[to.length] ?? 0;
}

const SHORT = 4;

/**
 * Whether a guess is plainly what the author meant: a small slip in a common word. A word with a capital may be a name of
 * hers, and one the checker finds far from any other may be her own: those are left for her to see one by one.
 */
export function isPlain(word: string, guess: string): boolean {
  if (word !== word.toLowerCase() || guess !== guess.toLowerCase() || /\s/.test(guess)) return false;
  return distance(word, guess) <= (word.length < SHORT ? 1 : 2);
}
