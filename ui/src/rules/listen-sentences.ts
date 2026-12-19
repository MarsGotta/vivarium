// Plain TypeScript, no framework: which sentence of the text the reading is on.

export interface Range {
  from: number;
  to: number;
}

export interface Sentence extends Range {
  blockId: string;
  text: string;
  fixed?: Range;
}

export function sameRange(first: Range, second: Range): boolean {
  return first.from === second.from && first.to === second.to;
}

/**
 * Whether two sentences are the same one. A sentence of a paragraph is told by its words and where they sit: splitting the
 * paragraph before it gives it a block of its own, and it is still the sentence being read. A block the editor cannot model
 * (its text is one unit) is told by its block as well.
 */
export function isSameSentence(first: Sentence, second: Sentence): boolean {
  if (first.fixed || second.fixed) {
    return first.blockId === second.blockId && sameRange(first, second) && first.text === second.text
      && first.fixed !== undefined && second.fixed !== undefined && sameRange(first.fixed, second.fixed);
  }
  return sameRange(first, second) && first.text === second.text;
}

/** The place in `sentences` of the one being read, or -1 when none of them is. */
export function matchingSentence(sentences: readonly Sentence[], spoken: Sentence | null): number {
  return spoken ? sentences.findIndex((sentence) => isSameSentence(sentence, spoken)) : -1;
}
