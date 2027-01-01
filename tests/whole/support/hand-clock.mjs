// A clock the test turns by hand, in the shape the rules ask for their timers.

/** Lets everything that waits for no time happen. */
export const turn = () => new Promise((resolve) => setImmediate(resolve));

export function handClock(start = 0) {
  let now = start;
  let next = 1;
  const waiting = new Map();
  return {
    now: () => now,
    timers: {
      set: (callback, milliseconds) => {
        waiting.set(next, { at: now + milliseconds, callback });
        return next++;
      },
      clear: (handle) => void waiting.delete(handle),
    },
    /** Time passes: what was to happen by then happens, in its order. */
    async advance(milliseconds) {
      const until = now + milliseconds;
      for (;;) {
        const [handle, due] = [...waiting].filter(([, { at }]) => at <= until).sort(([, a], [, b]) => a.at - b.at)[0] ?? [];
        if (!due) break;
        waiting.delete(handle);
        now = due.at;
        due.callback();
        await turn();
      }
      now = until;
      await turn();
    },
  };
}
