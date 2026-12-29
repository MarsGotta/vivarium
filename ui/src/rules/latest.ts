/** Asks questions whose answers may arrive out of order: only the answer to the last one is kept. */
export function lastAnswer(): <T>(ask: () => Promise<T>) => Promise<T | null> {
  let turn = 0;
  return async (ask) => {
    const mine = (turn += 1);
    // A question that fails leaves what was known before.
    const answer = await ask().catch(() => null);
    return mine === turn ? answer : null;
  };
}
