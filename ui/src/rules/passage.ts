// Plain TypeScript, no framework: a change told in the sentence it is in.

/** A stretch of a text that is to be replaced. */
export interface Change {
  readonly start: number;
  readonly end: number;
  readonly text: string;
}

/** A piece of a sentence: what stays, what goes and what comes in its place. */
export interface PassagePiece {
  readonly kind: 'same' | 'del' | 'add';
  readonly text: string;
}

/** How much of the sentence is shown at each side of the change: enough to know it, never the whole paragraph. */
const SIDE = 60;
const STARTS = /[.!?…]["»”']?\s|\n/g;
const ENDS = /[.!?…]["»”']?(?=\s)|\n/;

/** Where the words shown before `at` begin: the start of its sentence, or a whole word within reach. */
function startOf(text: string, at: number): number {
  const before = text.slice(0, at);
  const sentence = [...before.matchAll(STARTS)].at(-1);
  const from = sentence ? sentence.index + sentence[0].length : 0;
  if (at - from <= SIDE) return from;
  const space = before.indexOf(' ', at - SIDE);
  return space < 0 ? at - SIDE : space + 1;
}

/** Where the words shown after `at` end: the end of its sentence, or a whole word within reach. */
function endOf(text: string, at: number): number {
  const after = text.slice(at);
  const sentence = ENDS.exec(after);
  const to = sentence ? at + sentence.index + sentence[0].trimEnd().length : text.length;
  if (to - at <= SIDE) return to;
  const space = text.lastIndexOf(' ', at + SIDE);
  return space <= at ? at + SIDE : space;
}

/** The sentence around some changes, piece by piece; nothing when there is no change. */
export function passageAround(text: string, changes: readonly Change[]): PassagePiece[] | null {
  const sorted = [...changes].sort((a, b) => a.start - b.start);
  const [first, last] = [sorted[0], sorted.at(-1)];
  if (!first || !last) return null;
  const pieces: PassagePiece[] = [];
  const add = (kind: PassagePiece['kind'], words: string): void => void (words && pieces.push({ kind, text: words }));
  let at = startOf(text, first.start);
  for (const change of sorted) {
    add('same', text.slice(at, change.start));
    add('del', text.slice(change.start, change.end));
    add('add', change.text);
    at = change.end;
  }
  add('same', text.slice(at, endOf(text, at)));
  return pieces;
}

/** The sentence as it is now, which is what names it. */
export function passageNow(pieces: readonly PassagePiece[]): string {
  return pieces.filter(({ kind }) => kind !== 'add').map(({ text }) => text).join('');
}
