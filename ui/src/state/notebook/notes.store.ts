import { Injectable, computed, inject, signal } from '@angular/core';
import { notes as copy } from '../../copy/notes';
import { fill } from '../../copy/es';
import type { Block, BlockEdit, NotebookEntry } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { HeldForms } from '../library/held-forms';
import { type OpenNote, createdNote, draftOf, isDirty, readNote, saysNothingYet, startedNote, unchanged, withPart } from '../../rules/notebook/note-writing';
import { NotebookStore } from './notebook.store';
import { WorkStore } from '../writing/work.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** How long after she stops typing a note is saved. */
const PAUSE = 700;
/** How long a save takes before it is told. */
const SLOW = 200;
/** How long until a note that could not be written is tried again. */
const AGAIN = 5000;

/**
 * The notes of the notebook that are open or not yet written. What she types stays here until it is in its file, whatever
 * page she goes to; one save follows another, and one that fails is tried again by itself.
 */
@Injectable({ providedIn: 'root' })
export class NotesStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly notebook = inject(NotebookStore);
  private readonly forms = inject(HeldForms);
  private readonly all = signal<ReadonlyMap<string, OpenNote>>(new Map());
  /** The key of the note on screen. */
  readonly open = signal<string | null>(null);
  /** The notes that could not be read. */
  readonly unreadable = signal<ReadonlySet<string>>(new Set());
  /** The notes whose save is taking long. */
  readonly slow = signal<ReadonlySet<string>>(new Set());
  private readonly pauses = new Map<string, ReturnType<typeof setTimeout>>();
  private readonly running = new Map<string, Promise<boolean>>();
  /** The notes whose two texts are being put into versions, while she is asked which to keep. */
  private readonly keeping = new Map<string, Promise<boolean>>();
  private started = 0;
  /** The notes of the work that is open. */
  readonly held = computed(() => [...this.all().values()].filter((note) => note.work === this.openWork.id()));
  readonly current = computed(() => this.held().find((note) => note.key === this.open()) ?? null);

  note(key: string): OpenNote | null {
    return this.held().find((note) => note.key === key) ?? null;
  }

  /** The key of the note of a file: a new note keeps its own once it has one. */
  keyOf(id: string): string {
    return this.held().find((note) => note.id === id)?.key ?? id;
  }

  private put(note: OpenNote): void {
    this.all.update((all) => new Map(all).set(`${note.work}|${note.key}`, note));
  }

  private find(work: string, key: string): OpenNote | null {
    return this.all().get(`${work}|${key}`) ?? null;
  }

  private drop(work: string, key: string): void {
    clearTimeout(this.pauses.get(`${work}|${key}`));
    this.forms.drop(`note|${work}|${key}`);
    this.all.update((all) => new Map([...all].filter(([name]) => name !== `${work}|${key}`)));
  }

  /** Puts another note on screen; the one she leaves is saved, and let go once it is. */
  show(key: string | null): void {
    const left = this.current();
    this.open.set(key);
    if (left && left.key !== key) void this.leave(left);
    if (key !== null && !this.note(key)) void this.read(key);
  }

  private async leave({ work, key }: OpenNote): Promise<void> {
    if (await this.flush(work, key) && this.open() !== key) this.drop(work, key);
  }

  /** Starts a note with nothing in it; nothing is written until there is something. */
  begin(): void {
    const work = this.openWork.id();
    if (!work) return;
    const key = `new-${++this.started}`;
    this.put(startedNote(key, work));
    this.show(key);
  }

  /** Reads a note again from its file. */
  async read(id: string): Promise<void> {
    const work = this.openWork.id();
    if (!work) return;
    this.unreadable.update((ids) => new Set([...ids].filter((one) => one !== id)));
    try {
      const page = await this.engine.readNote(work, id);
      const held = this.find(work, id);
      if (!held || !isDirty(held)) this.put(readNote(work, page, (held?.loads ?? 0) + 1));
    } catch {
      this.unreadable.update((ids) => new Set([...ids, id]));
    }
  }

  /** A file changed under a note with nothing unsaved: it is read again. */
  follows(entry: NotebookEntry): void {
    const note = this.note(this.keyOf(entry.id));
    if (note && !isDirty(note) && !this.running.has(`${note.work}|${note.key}`) && note.revision !== entry.revision) void this.reread(note);
  }

  private async reread(note: OpenNote): Promise<void> {
    if (!note.id) return;
    try {
      const page = await this.engine.readNote(note.work, note.id);
      const now = this.find(note.work, note.key);
      if (now && !isDirty(now) && now.revision !== page.entry.revision) this.put({ ...readNote(note.work, page, now.loads + 1), key: note.key });
    } catch {
      this.drop(note.work, note.key);
    }
  }

  titled(key: string, title: string): void {
    const note = this.note(key);
    if (note && note.title !== title) this.changed({ ...note, title, changes: note.changes + 1 });
  }

  typed(key: string, part: number, edits: readonly BlockEdit[], held: readonly Block[]): void {
    const note = this.note(key);
    if (note) this.changed(withPart(note, part, edits, held));
  }

  private changed(note: OpenNote): void {
    const name = `${note.work}|${note.key}`;
    this.put(note);
    const place = {
      name: fill(copy.noteName, { title: note.title }),
      show: () => this.back(note),
      keep: async () => {
        if (!await this.flush(note.work, note.key)) throw new Error('not saved');
      },
    };
    this.forms.write(`note|${name}`, { value: note.changes, begun: note.written, place });
    clearTimeout(this.pauses.get(name));
    this.pauses.set(name, setTimeout(() => void this.flush(note.work, note.key), PAUSE));
  }

  /** Takes her back to a note she has not left saved, in its own work. */
  private async back({ work, key }: OpenNote): Promise<void> {
    if (!await this.work.reach(work)) return;
    await this.work.openNotebook(null, 'note');
    this.show(key);
  }

  /** Writes what is not written yet, one save after another. False when it could not be. */
  async flush(work: string, key: string): Promise<boolean> {
    const name = `${work}|${key}`;
    clearTimeout(this.pauses.get(name));
    for (let running = this.running.get(name); running; running = this.running.get(name)) await running;
    const note = this.find(work, key);
    if (!note || !isDirty(note)) return true;
    if (note.state === 'conflict') return false;
    const writing = this.write(note);
    this.running.set(name, writing);
    const written = await writing;
    this.running.delete(name);
    return written ? this.flush(work, key) : false;
  }

  private async write(note: OpenNote): Promise<boolean> {
    if (!note.id && saysNothingYet(note)) {
      this.settled(note, note.changes);
      return true;
    }
    this.put({ ...note, state: 'saving' });
    const late = setTimeout(() => this.slow.update((keys) => new Set([...keys, note.key])), SLOW);
    try {
      await this.send(note);
      this.settled(note, note.changes);
      this.notebook.reload();
      return true;
    } catch (error) {
      this.refused(note, error);
      return false;
    } finally {
      clearTimeout(late);
      this.slow.update((keys) => new Set([...keys].filter((one) => one !== note.key)));
    }
  }

  private async send(note: OpenNote): Promise<void> {
    if (!note.id) {
      const edits = [...(note.edits?.[0] ?? unchanged(note.held[0] ?? []))];
      const page = await this.engine.createNote(note.work, note.title, edits);
      this.put(createdNote(this.find(note.work, note.key) ?? note, page));
      return;
    }
    const saved = await this.engine.saveNote(note.work, note.id, draftOf(note));
    const now = this.find(note.work, note.key) ?? note;
    this.put({ ...now, revision: saved.revision, edited: saved.edited });
  }

  /** The changes up to `written` are in the file. */
  private settled(note: OpenNote, written: number): void {
    const now = this.find(note.work, note.key);
    if (!now) return;
    this.put({ ...now, written, state: 'rest' });
    if (now.changes === written) this.forms.drop(`note|${note.work}|${note.key}`);
  }

  private refused(note: OpenNote, error: unknown): void {
    const now = this.find(note.work, note.key);
    if (!now) return;
    const conflict = error instanceof EngineError && error.code === 'externalEditConflict';
    this.put({ ...now, state: conflict ? 'conflict' : 'failed' });
    const name = `${note.work}|${note.key}`;
    if (conflict) {
      if (now.id) void this.keepBoth(now, now.id);
      return;
    }
    this.pauses.set(name, setTimeout(() => void this.flush(note.work, note.key), AGAIN));
  }

  /** «Seguir con la de fuera»: what she had typed goes, and the file is read. False when nothing was done. */
  async follow(key: string): Promise<boolean> {
    const note = this.note(key);
    if (!note?.id) return true;
    if (!await this.bothKept(note, note.id)) return false;
    this.drop(note.work, key);
    this.notebook.reload();
    await this.read(note.id);
    if (this.unreadable().has(note.id)) this.open.set(null);
    return true;
  }

  /** Puts both texts in versions. True too where the space keeps none, which the question does not promise. */
  private keepBoth(note: OpenNote, id: string): Promise<boolean> {
    const kept = this.engine.keepBothNotes(note.work, id, draftOf(note))
      .then((done) => done || !this.openWork.keepsVersions(), () => false);
    this.keeping.set(`${note.work}|${note.key}`, kept);
    return kept;
  }

  /** Whichever she picks, the other one is in a version by then: tried again when it could not be, and false when it still cannot. */
  private async bothKept(note: OpenNote, id: string): Promise<boolean> {
    const name = `${note.work}|${note.key}`;
    const kept = await this.keeping.get(name) || await this.keepBoth(note, id);
    if (kept) this.keeping.delete(name);
    return kept;
  }

  /** «Mantener la mía»: hers is written over the file as it is now, or in its place when it is gone. False when nothing was done. */
  async keep(key: string): Promise<boolean> {
    const note = this.note(key);
    if (!note?.id) return true;
    if (!await this.bothKept(note, note.id)) return false;
    const revision = await this.engine.readNote(note.work, note.id).then((page) => page.entry.revision, () => '');
    this.put({ ...note, revision, state: 'rest', changes: note.changes + 1 });
    await this.flush(note.work, key);
    return true;
  }

  /** Takes a note out, after what she typed in it is saved. False when nothing was taken out. */
  async remove(key: string, entry: NotebookEntry | null): Promise<boolean> {
    const work = this.openWork.id();
    if (!work || !await this.flush(work, key)) return false;
    if (!await this.takeOut(work, this.find(work, key) ?? entry)) return false;
    this.drop(work, key);
    this.open.set(null);
    this.notebook.reload();
    return true;
  }

  /** Takes the note's file out; a note with no file yet only has to be let go. */
  private async takeOut(work: string, note: { id: string | null; revision: string } | null): Promise<boolean> {
    if (!note?.id) return true;
    return this.engine.deleteNotebookEntry(work, note.id, note.revision).then(() => true, () => false);
  }
}
