/**
 * The fragment the author sends to the chat, as the composer quotes it: a selection often ends a character too far,
 * on the opening guillemet of the next line of dialogue («…la botella. «»), or starts on a closing one. Whitespace
 * and a guillemet that has no partner inside the fragment are not part of what she meant to quote.
 */
export function tidyQuote(text: string): string {
  let quote = text.trim();
  for (;;) {
    const last = quote.at(-1);
    const first = quote[0];
    if (last === '«' && !quote.includes('»')) quote = quote.slice(0, -1).trimEnd();
    else if (first === '»' && !quote.includes('«')) quote = quote.slice(1).trimStart();
    else return quote;
  }
}

/** A stretch of one block of the part, as the editor reports a selection. */
export interface QuotedRange {
  blockId: string;
  start: number;
  end: number;
}

/**
 * The ranges of a selection with the same stray edges taken away as `tidyQuote` takes from its text, so that the
 * highlight in the editor covers what the composer quotes and no more: whitespace at either end, a closing guillemet at
 * the start with no opening one in the selection, and an opening one at the end with no closing one.
 * `textOf` gives the text of a block, to read the characters the ranges hold.
 */
export function tidyRanges<T extends QuotedRange>(ranges: readonly T[], textOf: (blockId: string) => string): T[] {
  const parts = ranges.map((range) => ({ range: { ...range }, text: textOf(range.blockId).slice(range.start, range.end) }));
  const trim = (): void => {
    for (;;) {
      const first = parts[0];
      if (!first) return;
      const kept = first.text.trimStart();
      first.range.start += first.text.length - kept.length;
      first.text = kept;
      if (kept) break;
      parts.shift();
    }
    for (;;) {
      const last = parts.at(-1);
      if (!last) return;
      const kept = last.text.trimEnd();
      last.range.end -= last.text.length - kept.length;
      last.text = kept;
      if (kept) break;
      parts.pop();
    }
  };
  const take = (part: { range: T; text: string } | undefined, side: 'start' | 'end'): void => {
    if (!part) return;
    if (side === 'end') {
      part.range.end -= 1;
      part.text = part.text.slice(0, -1);
    } else {
      part.range.start += 1;
      part.text = part.text.slice(1);
    }
  };
  trim();
  for (;;) {
    const whole = parts.map((part) => part.text).join('\n\n');
    if (whole.at(-1) === '«' && !whole.includes('»')) take(parts.at(-1), 'end');
    else if (whole[0] === '»' && !whole.includes('«')) take(parts[0], 'start');
    else break;
    trim();
  }
  return parts.map((part) => part.range);
}
