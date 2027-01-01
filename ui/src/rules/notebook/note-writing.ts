// Plain TypeScript, no framework: what an open note holds while the author writes in it, and what a change makes of it.
import type { Block, BlockEdit, NotePage, NotePart } from '../../engine/bindings';

/** Where a note stands with its file: nothing doing, being written, not written, or changed by another program too. */
export type NoteState = 'rest' | 'saving' | 'failed' | 'conflict';

/** Who speaks in one part of a note, and where the part starts in the file. */
export type Voice = Pick<NotePart, 'speaker' | 'mine' | 'proposal' | 'first'>;

export interface OpenNote {
  readonly key: string;
  readonly work: string;
  /** None until the new note has something in it. */
  readonly id: string | null;
  /** The file her edits are applied to, and the hash of the file as it is now. */
  readonly source: string;
  readonly revision: string;
  /** The blocks of `source`, by part. */
  readonly base: readonly (readonly Block[])[];
  readonly voices: readonly Voice[];
  readonly title: string;
  readonly edits: readonly (readonly BlockEdit[])[] | null;
  /** The blocks as the editors hold them, to show them again. */
  readonly held: readonly (readonly Block[])[];
  readonly conversation: string | null;
  readonly date: string | null;
  readonly edited: string | null;
  /** How many times she has changed it, and how many of those are in the file. */
  readonly changes: number;
  readonly written: number;
  readonly state: NoteState;
  /** Raised when the editors have to be filled again. */
  readonly loads: number;
}

export const isDirty = (note: OpenNote): boolean => note.changes !== note.written;

/** The words of a part, one line for each block. */
export function wordsOf(blocks: readonly Block[]): string[] {
  return blocks.flatMap((block) => (block.kind === 'paragraph' ? [block.runs.map((run) => run.text).join('')] : []));
}

/** Whether there is nothing in a note yet: it gets no file. */
export function saysNothingYet(note: OpenNote): boolean {
  const written = (block: Block): boolean => block.kind !== 'paragraph' || block.runs.some((run) => run.text.trim() !== '');
  return !note.title.trim() && !note.held.some((part) => part.some(written));
}

export function startedNote(key: string, work: string): OpenNote {
  return {
    key, work, id: null, source: '', revision: '', base: [[]], voices: [{ speaker: null, mine: true, proposal: false, first: 0 }], title: '', edits: null,
    held: [[]], conversation: null, date: null, edited: null, changes: 0, written: 0, state: 'rest', loads: 0,
  };
}

export function readNote(work: string, page: NotePage, loads = 0): OpenNote {
  const blocks = page.parts.map((part) => part.blocks);
  return {
    ...startedNote(page.entry.id, work), id: page.entry.id, source: page.source, revision: page.entry.revision, base: blocks, held: blocks,
    voices: page.parts.map(({ speaker, mine, proposal, first }) => ({ speaker, mine, proposal, first })), title: page.title,
    conversation: page.entry.conversation ?? null, date: page.entry.date, edited: page.entry.edited, loads,
  };
}

/** What the file of a note just created makes of the open one: her edits are applied to it from no text at all. */
export function createdNote(note: OpenNote, page: NotePage): OpenNote {
  return { ...note, id: page.entry.id, source: page.source, revision: page.entry.revision, date: page.entry.date };
}

/** A change of one part. */
export function withPart(note: OpenNote, at: number, edits: readonly BlockEdit[], held: readonly Block[]): OpenNote {
  const all = note.voices.map((_, part) => (part === at ? edits : note.edits?.[part] ?? unchanged(note.base[part] ?? [])));
  return { ...note, edits: all, held: note.held.map((blocks, part) => (part === at ? held : blocks)), changes: note.changes + 1 };
}

/** The edits that leave the blocks of the file as they are. */
export function unchanged(blocks: readonly Block[]): BlockEdit[] {
  return blocks.map((block): BlockEdit => {
    if (block.kind === 'paragraph') return { kind: 'paragraph', id: block.id, runs: block.runs };
    if (block.kind === 'rich') return { kind: 'rich', id: block.id, node: block.node };
    if (block.kind === 'media') return { kind: 'media', id: block.id, fileKind: block.fileKind, text: block.text, path: block.path };
    return { kind: 'fixed', id: block.id, text: block.text };
  });
}

/** What is sent to be saved. */
export function draftOf(note: OpenNote): { revision: string; source: string; title: string; parts: BlockEdit[][] } {
  const parts = note.voices.map((_, part) => [...(note.edits?.[part] ?? unchanged(note.base[part] ?? []))]);
  return { revision: note.revision, source: note.source, title: note.title, parts };
}
