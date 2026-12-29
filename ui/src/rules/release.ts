// What the author said of one block: «Solo para mí» or «Que salga». In the file it is an HTML comment on the line before the
// block; in the editor it is an attribute of the block it speaks of.

export type BlockMark = 'only-me' | 'goes-out';

export const MARK = 'vvMark';
/** The id the engine gave to the line that holds the mark. */
export const MARK_ID = 'vvMarkId';

const LINE = /^\s*<!-- vivarium: (only-me|goes-out) -->\s*$/;

export function markOf(text: string): BlockMark | null {
  return (LINE.exec(text)?.[1] as BlockMark | undefined) ?? null;
}

export function markText(mark: BlockMark): string {
  return `<!-- vivarium: ${mark} -->`;
}

/** The mark a block needs so that it stays in Vivarium, or goes out, as asked: none when its species does that by itself. */
export function markFor(kept: boolean, keptByDefault: boolean): BlockMark | null {
  if (kept === keptByDefault) return null;
  return kept ? 'only-me' : 'goes-out';
}
