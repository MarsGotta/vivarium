// When she last wrote in the text, so that what arrives from outside waits until she pauses (E16).
let wrote = 0;

export const noteTyping = (at: number = Date.now()): void => {
  wrote = at;
};

/** How long is left, in milliseconds, until she has been quiet for `quiet`. */
export const leftToQuiet = (quiet: number, at: number = Date.now()): number => Math.max(0, wrote + quiet - at);
