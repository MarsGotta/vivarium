import { Injectable, computed, inject, resource, signal, linkedSignal } from '@angular/core';
import { es } from '../../copy/es';
import { notes } from '../../copy/notes';
import type { DecisionMark, MarkedEntry, Notebook, NotebookEdit, NotebookEntry, RetiredPlace } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { type Standing, needsSearch, placesTelling, standingOf } from '../../rules/notebook/notebook';
import { RootStore } from '../roots/root.store';
import { WorkStore } from '../writing/work.store';
import { OpenWorkStore } from '../tree/open-work.store';
import { Notices } from '../base/notices.store';

/** What went wrong with the last thing the author did in the Cuaderno. */
export type NotebookIssue = 'create' | 'save' | 'conflict';

/** The Cuaderno: the work's notebook as the engine reads it, the entry open and the one being started. */
@Injectable({ providedIn: 'root' })
export class NotebookStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly tick = signal(0);
  /** Changes whenever something in the Cuaderno may have, for whoever counts its entries while it is closed. */
  readonly changes = this.tick.asReadonly();

  private readonly edited = signal<string | null>(null);
  /** The entry that is open, by its id. */
  readonly selected = this.edited.asReadonly();
  /** An entry asked to be read at the right, as the search does: Decisiones and Revisiones follow it, without its form. */
  private readonly sought = signal<string | null>(null);
  readonly reveal = this.sought.asReadonly();
  private readonly started = signal<string | null>(null);
  /** The kind a new entry is being started for. */
  readonly creating = this.started.asReadonly();
  readonly busy = signal(false);
  readonly issue = signal<NotebookIssue | null>(null);
  private readonly notices = inject(Notices);
  private readonly seed = signal('');
  /** What the next new decision starts written with: a reason the author turns into one. */
  readonly draft = this.seed.asReadonly();

  readonly data = resource({
    params: () => {
      const work = this.openWork.id();
      return this.roots.notebookOpen() && work ? { work, tick: this.tick() } : undefined;
    },
    loader: ({ params }) => this.engine.notebook(params.work),
  });
  /** The last notebook read of the work, kept while it is read again, so that the page does not go away under her. */
  private readonly read = linkedSignal<{ work: string | undefined; value: Notebook | undefined }, Notebook | undefined>({
    source: () => ({ work: this.openWork.id(), value: this.data.hasValue() ? this.data.value() : undefined }),
    computation: (now, previous) => now.value ?? (previous?.source.work === now.work ? previous?.value : undefined),
  });
  readonly loaded = computed(() => this.read() !== undefined);
  readonly sections = computed(() => this.read()?.sections ?? []);
  /** The section the page is about, when it is about one; the others are left for their own pages. */
  readonly section = this.roots.notebookSection;
  readonly shown = computed(() => {
    const only = this.section();
    // Notas are written on their own page: the whole Cuaderno does not draw them.
    return this.sections().filter((section) => (only ? section.kind === only : section.kind !== 'note'));
  });
  /**
   * Every text of the work the team reads that still tells a retired phrase (branches and the notes beside them,
   * documents, roots and the notebook's entries), found by the engine in one search, the one Salud used, and read
   * again whenever the entries change. When the search fails, every entry is taken as held in the text.
   */
  readonly places = resource({
    params: () => {
      const work = this.openWork.id();
      const watched = this.sections().flatMap((section) => section.entries).filter(needsSearch);
      const key = watched.map((entry) => `${entry.id}@${entry.revision}`).join(',');
      return work && watched.length ? { work, key } : undefined;
    },
    loader: async ({ params }) => {
      try {
        return await this.engine.retiredEverywhere(params.work);
      } catch {
        return [] as RetiredPlace[];
      }
    },
  });
  private readonly found = computed(() => (this.places.hasValue() ? this.places.value() : []));
  /** The entries by their id, so that each finds its own phrases. */
  private readonly byId = computed(() => new Map(this.sections().flatMap((section) => section.entries).map((entry) => [entry.id, entry])));

  /** Whether the search of the whole work has answered. */
  readonly searched = computed(() => this.places.hasValue());

  constructor() {
    // What another device wrote is read as it arrives; what she is typing stays in its form.
    this.engine.onCloudArrived(() => this.reload()).catch(() => undefined);
  }

  /** Searches the work again, after a change that may have mended a place. */
  searchAgain(): void {
    this.places.reload();
  }

  /** The places that still tell the old version of an entry, with only its own phrases; none until the search has answered. */
  placesOf(id: string): readonly RetiredPlace[] {
    const entry = this.byId().get(id);
    return entry && needsSearch(entry) ? placesTelling(this.found(), entry) : [];
  }

  /** Where a decision stands, from its state and what the search found. */
  standing(entry: NotebookEntry): Standing {
    return standingOf(entry, this.placesOf(entry.id));
  }

  /** Reads the notebook again. */
  reload(): void {
    this.tick.update((value) => value + 1);
  }

  /** Opens the entry in its form; none closes the form. */
  select(id: string | null): void {
    this.edited.set(id);
  }

  /** An entry to be read at the right is asked for; none once the page has shown it. */
  askToRead(id: string | null): void {
    this.sought.set(id);
  }

  /** The box of a new entry has words in it: it stays open for them. */
  writing(kind: string): void {
    this.started.set(kind);
  }

  /** What the next new decision is to start written with; empty once its box has taken it. */
  begin(words: string): void {
    this.seed.set(words);
  }

  open(id: string | null): void {
    this.issue.set(null);
    this.edited.set(this.selected() === id ? null : id);
  }

  startEntry(kind: string | null): void {
    this.issue.set(null);
    this.started.set(kind);
  }

  /** Opens the page of a kind with its new entry being started. */
  async showNewEntry(kind: string): Promise<void> {
    await this.work.openNotebook(null, kind);
    this.startEntry(kind);
  }

  /** Creates the entry and opens it. False when it could not be created. */
  async create(kind: string, title: string, about: string | null): Promise<boolean> {
    const work = this.openWork.id();
    if (!work || this.busy() || !title.trim()) return false;
    this.busy.set(true);
    this.issue.set(null);
    try {
      const made = await this.engine.createNotebookEntry(work, kind, title.trim(), about);
      this.started.set(null);
      this.edited.set(made.id);
      this.reload();
      return true;
    } catch {
      this.issue.set('create');
      return false;
    } finally {
      this.busy.set(false);
    }
  }

  /** Writes a decision down from another page, which stays where it is. */
  noteDecision(workId: string, title: string, about: string | null): Promise<boolean> {
    return this.engine.createNotebookEntry(workId, 'decision', title, about).then(() => true, () => false);
  }

  /** Takes a note out of the Cuaderno, over the revision she saw: a copy stays in the versions. */
  takeOut(workId: string, note: NotebookEntry): Promise<void> {
    return this.engine.deleteNotebookEntry(workId, note.id, note.revision);
  }

  /** Says what was done, with the way back when there is one. */
  private say(text: string, undo: string | null): void {
    const action = undo ? { label: es.notebook.pages.undo, run: () => void this.undo(undo) } : null;
    this.notices.say({ text, icon: 'check', action });
  }

  /** Says that something was done, with no way back. */
  told(text: string): void {
    this.say(text, null);
  }

  /** Puts back what the last action changed; when the file changed since, says so and writes nothing. */
  private async undo(token: string): Promise<void> {
    const work = this.openWork.id();
    if (!work) return;
    try {
      await this.engine.takeBack(work, token);
    } catch {
      this.notices.say({ text: es.notebook.pages.changedSince });
    }
    this.reload();
  }

  private async act(done: string, write: (work: string) => Promise<MarkedEntry>): Promise<NotebookEntry | null> {
    const work = this.openWork.id();
    if (!work || this.busy()) return null;
    this.busy.set(true);
    this.issue.set(null);
    try {
      const { entry, undo } = await write(work);
      this.say(done, undo.undo);
      this.reload();
      return entry;
    } catch (error) {
      this.issue.set(error instanceof EngineError && error.code === 'externalEditConflict' ? 'conflict' : 'save');
      return null;
    } finally {
      this.busy.set(false);
    }
  }

  /** One of the decision's buttons. */
  mark(entry: NotebookEntry, mark: DecisionMark): Promise<NotebookEntry | null> {
    const words = es.notebook.pages;
    const done = mark === 'settled' ? words.markedSettled : mark === 'retired' ? words.markedRetired : words.markedRestored;
    return this.act(done, (work) => this.engine.markDecision(work, entry.id, entry.revision, mark));
  }

  /** A new decision as the author wrote it. When it could not be written, the page says it was not created. */
  async writeDown(text: string): Promise<NotebookEntry | null> {
    const entry = await this.act(es.notebook.pages.savedDecision, (work) => this.engine.writeDownDecision(work, text));
    if (!entry && this.issue() !== null) this.issue.set('create');
    return entry;
  }

  /** Keeps a conversation of the chat as a note, from wherever the chat is. False when it could not be. */
  async keepConversation(id: string): Promise<boolean> {
    const kept = await this.act(es.notebook.pages.savedConversation, (work) => this.engine.saveConversationAsNote(work, id));
    // The notice says it, with the way to try again: nothing went wrong in the Cuaderno's page.
    if (!kept) {
      this.issue.set(null);
      const retry = { label: notes.retry, run: () => void this.keepConversation(id) };
      this.notices.say({ text: notes.talkNotSaved, icon: 'info', action: retry });
    }
    return kept !== null;
  }

  /** The reason of a revision. */
  saveReason(entry: NotebookEntry, text: string): Promise<NotebookEntry | null> {
    const edit: NotebookEdit = { title: null, date: null, about: null, decidedBy: null, decision: null, replaces: null, state: null, phrases: null, text, media: null };
    return this.act(es.notebook.pages.savedReason, (work) => this.engine.editNotebookEntry(work, entry.id, entry.revision, edit));
  }

  /** Saves the author's changes to an entry. Gives the entry as saved, or nothing when it could not be. */
  save(entry: NotebookEntry, edit: NotebookEdit): Promise<NotebookEntry | null> {
    const words = es.notebook.pages;
    const done = entry.kind === 'revision' ? words.savedReason : entry.kind === 'note' ? words.savedNote : words.savedDecision;
    return this.act(done, (work) => this.engine.editNotebookEntry(work, entry.id, entry.revision, edit));
  }
}
