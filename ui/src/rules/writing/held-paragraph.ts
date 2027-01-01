// Plain TypeScript, no framework: a paragraph of a document that the author is writing where a Vista draws it. The document's
// own editor holds her words too, so that they are saved as its typing is; this says which of its blocks they are, and finds
// them again when the file changed elsewhere and its blocks were numbered anew. A block's id only says where it stands: a
// paragraph is found by what it said, and one that cannot be told from another is not guessed.
import type { Block, BlockEdit } from '../../engine/bindings';
import { blockKey, blockOfEdit, saysNothing } from './blocks';

/** A paragraph the text has, or where a new one goes: after a block, or at the end with null. */
export type ParagraphPlace = { replace: string } | { after: string | null };

/** What stands right before the paragraph: a block of the document, or one of its ends when there is none. */
type Before = 'start' | 'end' | Block;

/** A change for the document: `blocks` in place of the blocks `replaced`, or after `before` when it held none. */
export interface ParagraphChange {
  replaced: readonly string[];
  before: Before;
  blocks: readonly Block[];
}

const keysOf = (blocks: readonly Block[]): string => JSON.stringify(blocks.map(blockKey));

/** A paragraph Esc let go of: what the author had typed, and what the document reads where it goes back. */
export interface LetGo {
  /** The paragraph as it reads again, or null for a new one. */
  was: Block | null;
  /** The block a new paragraph goes after, or null for the end of the text. */
  after: Block | null;
  words: readonly Block[];
}

/**
 * Where the words go back among the blocks the document holds now, and named as it names them. Null when that place is
 * gone, reads otherwise, or cannot be told from another that reads the same.
 */
export function goingBack(blocks: readonly Block[], { was, after, words }: LetGo): { place: ParagraphPlace; words: readonly Block[] } | null {
  const wanted = was ?? after;
  if (!wanted) return { place: { after: null }, words };
  const key = blockKey(wanted);
  const [found, ...others] = blocks.filter((block) => blockKey(block) === key);
  if (!found || others.length) return null;
  if (!was) return { place: { after: found.id }, words };
  return { place: { replace: found.id }, words: words.map((block) => (block.id === was.id ? { ...block, id: found.id } : block)) };
}

export class HeldParagraph {
  private readonly original: readonly Block[];
  private before: Before;
  /** Its blocks as the document's editor holds them now, and as the file held them at the last save. */
  private shown: readonly Block[];
  private saved: readonly Block[];
  /** What the author wrote, or null while it reads as it did when she opened it. */
  private words: readonly Block[] | null = null;
  /** The id each block of the small editor has in the document, by the id it has there. */
  private names = new Map<string, string>();
  private readonly newId: () => string;

  private constructor(original: readonly Block[], before: Before, newId: () => string) {
    this.original = original;
    this.before = before;
    this.shown = original;
    this.saved = original;
    this.newId = newId;
    for (const block of original) this.names.set(block.id, block.id);
  }

  /** The paragraph at `place` among the blocks the document holds, or null when they have no such block. */
  static at(blocks: readonly Block[], place: ParagraphPlace, newId: () => string): HeldParagraph | null {
    if ('after' in place && place.after === null) return new HeldParagraph([], 'end', newId);
    const id = 'replace' in place ? place.replace : place.after;
    const at = blocks.findIndex((block) => block.id === id);
    const block = blocks[at];
    if (!block) return null;
    return 'replace' in place ? new HeldParagraph([block], blocks[at - 1] ?? 'start', newId) : new HeldParagraph([], block, newId);
  }

  /** Whether the author wrote anything in it since she opened it. */
  get written(): boolean {
    return this.words !== null;
  }

  /** Whether a block of the document is one of its own, now or as the file holds it. */
  owns(id: string): boolean {
    return [...this.names.values()].includes(id);
  }

  /** Takes what the small editor holds, or null when it reads as it did at first; what the document has to change, or null for nothing. */
  write(words: readonly Block[] | null): ParagraphChange | null {
    const kept = (words ?? []).filter((block) => !saysNothing(block));
    this.words = kept.length ? kept : null;
    const blocks = (this.words ?? this.original).map((block) => ({ ...block, id: this.nameOf(block.id) }));
    const change = { replaced: this.shown.map((block) => block.id), before: this.before, blocks };
    const same = keysOf(blocks) === keysOf(this.shown) && blocks.every((block, at) => block.id === this.shown[at]?.id);
    if (same) return null;
    this.shown = blocks;
    return change;
  }

  /** The words again, for a document that was just read anew. */
  again(): ParagraphChange | null {
    return this.write(this.words);
  }

  /** The file holds these edits now. */
  wasSaved(edits: readonly BlockEdit[]): void {
    this.saved = edits.flatMap((edit) => {
      const block = blockOfEdit(edit, this.newId);
      return block && this.owns(block.id) ? [block] : [];
    });
  }

  /** Whether it has one sure place among the blocks of a file that changed elsewhere. */
  fits(blocks: readonly Block[]): boolean {
    return this.find(blocks) !== null;
  }

  /** The document holds these blocks now: the paragraph is the one that reads as it was saved. False when its place is not sure. */
  follow(blocks: readonly Block[]): boolean {
    const at = this.find(blocks);
    if (at === null) return false;
    const found = blocks.slice(at, at + this.saved.length);
    const names = new Map([...this.names].flatMap(([own, name]): [string, string][] => {
      const to = found[this.saved.findIndex((block) => block.id === name)];
      return to ? [[own, to.id]] : [];
    }));
    if (found.length || typeof this.before !== 'string') this.before = blocks[at - 1] ?? 'start';
    this.names = names;
    this.shown = found;
    this.saved = found;
    return true;
  }

  /** The id a block of the small editor has in the document: its own when the document has it, else a new one, never an old number. */
  private nameOf(own: string): string {
    const known = this.names.get(own);
    if (known !== undefined) return known;
    const fresh = this.newId();
    this.names.set(own, fresh);
    return fresh;
  }

  /** Where it stands among `blocks`: at the only place that reads as it was saved, or after the only block that reads as the one it goes after. */
  private find(blocks: readonly Block[]): number | null {
    if (!this.saved.length && typeof this.before === 'string') return this.before === 'start' ? 0 : blocks.length;
    const wanted = this.saved.length ? this.saved : typeof this.before === 'string' ? [] : [this.before];
    const keys = blocks.map(blockKey);
    const run = wanted.map(blockKey);
    const places = keys.flatMap((_, at) => (run.every((one, step) => keys[at + step] === one) ? [at] : []));
    const [place] = places;
    if (place === undefined || places.length > 1) return null;
    return this.saved.length ? place : place + 1;
  }
}
