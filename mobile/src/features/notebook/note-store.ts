// The notes she has open or not yet written, as the desktop's `NotesStore` keeps them: what she types stays here until it is in
// its file, whatever page she goes to; a save follows a pause, one that fails is tried again by itself, and one the file no
// longer matches puts both texts in versions and waits for her. The bridge's writes are synchronous, so nothing here overlaps.
import type { Block, BlockEdit, NotebookEntry, NotePage } from '@engine/bindings';
import { createdNote, draftOf, isDirty, readNote, saysNothingYet, startedNote, unchanged, withPart, type OpenNote } from '@ui/rules/notebook/note-writing';

import { isOf } from '../../platform/held';
import { readHeldNotes, writeHeldNotes, type HeldNote } from '../../space/held-notes';

/** How long after she stops typing a note is saved. */
export const PAUSE = 700;
/** How long until a note that could not be written is tried again. */
export const AGAIN = 5000;

/** What the store asks of the bridge. */
export interface NoteBridge {
  linkedSpace?(): string | null | undefined;
  readNote(workId: string, id: string): string;
  createNotePage(workId: string, title: string, editsJson: string): string;
  saveNote(workId: string, id: string, draftJson: string): string;
  keepBothNotes(workId: string, id: string, draftJson: string): void;
  removeNote(workId: string, id: string, revision: string): void;
}

const nameOf = (work: string, key: string): string => `${work}|${key}`;

export class NoteStore {
  private bridge: NoteBridge | null = null;
  private all = new Map<string, OpenNote>();
  private readonly lost = new Set<string>();
  private readonly timers = new Map<string, ReturnType<typeof setTimeout>>();
  private readonly listeners = new Set<() => void>();
  /** Held for a space that is not the one bound: kept on the device as they are, and written in none. */
  private others: HeldNote[] = [];
  private refusing = false;
  private started = 0;
  /** Raised at every change, and at every write to the folder. */
  version = 0;
  writes = 0;

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  private changed(): void {
    this.version += 1;
    for (const listener of this.listeners) listener();
  }

  /** Forgets everything in memory; what is held on the device stays. */
  reset(): void {
    for (const timer of this.timers.values()) clearTimeout(timer);
    this.timers.clear();
    this.all = new Map();
    this.others = [];
    this.lost.clear();
    this.bridge = null;
    this.refusing = false;
  }

  /** The space she was writing in is gone from the device: what was held for it goes with it. */
  forget(): void {
    const others = this.others;
    this.reset();
    writeHeldNotes(others);
    this.changed();
  }

  /** The space it writes to. What the device holds for that space comes back and is written; the memory of another one goes. */
  bind(bridge: NoteBridge): void {
    if (this.bridge === bridge) return;
    this.reset();
    this.bridge = bridge;
    const space = this.space();
    const held = readHeldNotes();
    this.others = held.filter((note) => !isOf(note, space));
    const mine = held.filter((note) => isOf(note, space));
    for (const { space: _, ...note } of mine) this.all.set(nameOf(note.work, note.key), { ...note, state: 'rest', loads: note.loads + 1 });
    // A new note's key must not be taken again while the old one waits.
    this.started = Math.max(this.started, ...held.map((note) => Number(/^new-(\d+)$/.exec(note.key)?.[1] ?? 0)));
    for (const note of mine) this.flush(note.work, note.key);
  }

  /** Which space is bound: the Mac's id of it, asked each time, as the first sync gives it. */
  private space(): string | null {
    try {
      return this.bridge?.linkedSpace?.() ?? null;
    } catch {
      return null;
    }
  }

  private hold(): void {
    const space = this.space();
    writeHeldNotes([...this.others, ...[...this.all.values()].filter(isDirty).map((note) => ({ ...note, space }))]);
  }

  /** What is not in its file, after trying once more to write it. */
  unwritten(): OpenNote[] {
    this.flushAll();
    return [...this.all.values()].filter(isDirty);
  }

  note(work: string, key: string): OpenNote | null {
    return this.all.get(nameOf(work, key)) ?? null;
  }

  /** The notes of the work that are not in their files. */
  unsaved(work: string): OpenNote[] {
    return [...this.all.values()].filter((note) => note.work === work && isDirty(note));
  }

  /** The key of the note of a file: a new note keeps its own once it has one. */
  keyOf(work: string, id: string): string {
    return [...this.all.values()].find((note) => note.work === work && note.id === id)?.key ?? id;
  }

  unreadable(work: string, key: string): boolean {
    return this.lost.has(nameOf(work, key));
  }

  private put(note: OpenNote): void {
    this.all.set(nameOf(note.work, note.key), note);
    this.hold();
    this.changed();
  }

  private drop(work: string, key: string): void {
    clearTimeout(this.timers.get(nameOf(work, key)));
    this.all.delete(nameOf(work, key));
    this.hold();
    this.changed();
  }

  private page(work: string, id: string): NotePage | null {
    try {
      return JSON.parse(this.bridge!.readNote(work, id)) as NotePage;
    } catch {
      return null;
    }
  }

  /** Reads a note from its file, unless it is here already. */
  open(work: string, key: string): void {
    if (this.note(work, key) || /^new-/.test(key)) return;
    const page = this.page(work, key);
    if (page) {
      this.lost.delete(nameOf(work, key));
      this.put(readNote(work, page));
    } else {
      this.lost.add(nameOf(work, key));
      this.changed();
    }
  }

  /** Starts a note with nothing in it; nothing is written until there is something. */
  begin(work: string): string {
    const key = `new-${++this.started}`;
    this.put(startedNote(key, work));
    return key;
  }

  titled(work: string, key: string, title: string): void {
    const note = this.note(work, key);
    if (note && note.title !== title) this.typedIn({ ...note, title, changes: note.changes + 1 });
  }

  typed(work: string, key: string, part: number, edits: readonly BlockEdit[], held: readonly Block[]): void {
    const note = this.note(work, key);
    if (note) this.typedIn(withPart(note, part, edits, held));
  }

  private typedIn(note: OpenNote): void {
    this.put(note);
    this.later(note.work, note.key, PAUSE);
  }

  private later(work: string, key: string, after: number): void {
    const name = nameOf(work, key);
    clearTimeout(this.timers.get(name));
    this.timers.set(name, setTimeout(() => this.flush(work, key), after));
  }

  /** Writes what is not written yet. False when it could not be. */
  flush(work: string, key: string): boolean {
    const name = nameOf(work, key);
    clearTimeout(this.timers.get(name));
    const note = this.note(work, key);
    if (!note || !isDirty(note)) return true;
    if (note.state === 'conflict' || !this.bridge) return false;
    if (!note.id && saysNothingYet(note)) {
      this.put({ ...note, written: note.changes, state: 'rest' });
      return true;
    }
    try {
      if (this.refusing) throw new Error('the screenshot asks for it');
      return this.send(note);
    } catch {
      this.put({ ...note, state: 'failed' });
      this.later(work, key, AGAIN);
      return false;
    }
  }

  private send(note: OpenNote): boolean {
    const bridge = this.bridge!;
    if (!note.id) {
      const edits = note.edits?.[0] ?? unchanged(note.held[0] ?? []);
      const page = JSON.parse(bridge.createNotePage(note.work, note.title, JSON.stringify(edits))) as NotePage;
      this.writes += 1;
      this.put({ ...createdNote(note, page), written: note.changes, state: 'rest' });
      return true;
    }
    const saved = JSON.parse(bridge.saveNote(note.work, note.id, JSON.stringify(draftOf(note)))) as NotebookEntry | null;
    if (!saved) {
      this.put({ ...note, state: 'conflict' });
      this.bothKept(note);
      return false;
    }
    this.writes += 1;
    this.put({ ...note, revision: saved.revision, edited: saved.edited, written: note.changes, state: 'rest' });
    return true;
  }

  /** Both texts go into versions before she is asked, so that whichever she picks the other is kept. */
  private bothKept(note: OpenNote): boolean {
    try {
      this.bridge!.keepBothNotes(note.work, note.id!, JSON.stringify(draftOf(note)));
      return true;
    } catch {
      return false;
    }
  }

  /** For a screenshot launch only: no save of this run goes through. */
  refuse(): void {
    this.refusing = true;
  }

  /** For a screenshot launch only: the open note stands as one another program changed. */
  outside(work: string, key: string): void {
    const note = this.note(work, key);
    if (note) this.put({ ...note, state: 'conflict', changes: note.changes + 1 });
  }

  flushAll(): void {
    for (const note of [...this.all.values()]) this.flush(note.work, note.key);
  }

  /** She leaves the note: it is written, and let go once it is. */
  leave(work: string, key: string): void {
    if (this.flush(work, key)) this.drop(work, key);
  }

  /** A sync may have changed files: each open note with nothing unsaved is read again, and one that is gone is let go. */
  follows(work: string): void {
    for (const note of [...this.all.values()]) {
      if (note.work !== work || !note.id || isDirty(note)) continue;
      const page = this.page(work, note.id);
      if (!page) this.drop(work, note.key);
      else if (page.entry.revision !== note.revision) this.put({ ...readNote(work, page, note.loads + 1), key: note.key });
    }
  }

  /** «Seguir con la de fuera»: what she had typed goes, and the file is read. False when nothing was done. */
  follow(work: string, key: string): boolean {
    const note = this.note(work, key);
    if (!note?.id || !this.bothKept(note)) return false;
    const page = this.page(work, note.id);
    if (page) this.put({ ...readNote(work, page, note.loads + 1), key });
    else this.drop(work, key);
    return true;
  }

  /** «Mantener la mía»: hers is written over the file as it is now, or in its place when it is gone. False when nothing was done. */
  keep(work: string, key: string): boolean {
    const note = this.note(work, key);
    if (!note?.id || !this.bothKept(note)) return false;
    const revision = this.page(work, note.id)?.entry.revision ?? '';
    this.put({ ...note, revision, state: 'rest', changes: note.changes + 1 });
    this.flush(work, key);
    return true;
  }

  /** Takes a note out, after what she typed in it is saved. False when nothing was taken out. */
  remove(work: string, key: string, entry: Pick<NotebookEntry, 'id' | 'revision'> | null): boolean {
    if (!this.flush(work, key)) return false;
    const note = this.note(work, key) ?? entry;
    try {
      if (note?.id) this.bridge!.removeNote(work, note.id, note.revision);
    } catch {
      return false;
    }
    this.writes += 1;
    this.drop(work, key);
    return true;
  }
}

export const noteStore = new NoteStore();
