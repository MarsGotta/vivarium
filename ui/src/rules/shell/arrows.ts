/** Where the arrows go in a group of choices and in a menu drawn by hand: one place among `count`, going round. */

const AROUND: Readonly<Record<string, number>> = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 };

/** The choice an arrow goes to from the one at `at`, or nothing when the key moves no choice. */
export function choiceAt(key: string, at: number, count: number): number | null {
  const step = AROUND[key];
  return step === undefined || at < 0 ? null : (at + step + count) % count;
}

/** The entry of a menu a key goes to from the one at `at`: up and down go round, Home and End go to the ends. */
export function entryAt(key: string, at: number, count: number): number | null {
  const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: -1 }[key];
  return to === undefined || at < 0 ? null : (to + count) % count;
}
