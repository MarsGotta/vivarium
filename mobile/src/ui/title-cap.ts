// A title grows with her text until it is as large as the text under it at the largest size, and no further.

/** The body's 17 points at the largest size of text. */
const BODY_LARGEST = 56;

export const titleCap = (size: number): number => Math.max(1.6, BODY_LARGEST / size);
