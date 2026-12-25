import { Injectable, computed, inject, resource, signal, linkedSignal } from '@angular/core';
import { es } from '../copy/es';
import { notes } from '../copy/notes';
import type { DecisionMark, MarkedEntry, Notebook, NotebookEdit, NotebookEntry, RetiredPlace } from '../engine/bindings';
import { EngineError } from '../engine/client';
import { Engine } from '../engine/engine.service';
import { type Standing, needsSearch, placesTelling, standingOf } from '../rules/notebook';
import { RootStore } from './root.store';
import { WorkStore } from './work.store';

/** What went wrong with the last thing the author did in the Cuaderno. */
export type NotebookIssue = 'create' | 'save' | 'conflict';

/** How long a passing notice stays, with its «Deshacer». */
const NOTICE = 8000;

/** What was just done from a page, its drawing and what can be done about it. */
export interface NotebookNotice {
  readonly text: string;
  readonly icon: string;
  readonly action: string | null;
  readonly act: (() => void) | null;
}

/** The Cuaderno: the work's notebook as the engine reads it, the entry open and the one being started. */
@Injectable({ providedIn: 'root' })
export class NotebookStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly roots = inject(RootStore);
  private readonly tick = signal(0);
  /** Changes whenever something in the Cuaderno may have, for whoever counts its entries while it is closed. */
  readonly changes = this.tick.asReadonly();

  /** The entry that is open, by its id. */
  readonly selected = signal<string | null>(null);
  /** An entry asked to be read at the right, as the search does: Decisiones and Revisiones follow it, without its form. */
  readonly reveal = signal<string | null>(null);
  /** The kind a new entry is being started for. */
  readonly creating = signal<string | null>(null);
  readonly busy = signal(false);
  readonly issue = signal<NotebookIssue | null>(null);
  readonly notice = signal<NotebookNotice | null>(null);
  /** What the next new decision starts written with: a reason the author turns into one. */
  readonly draft = signal('');
  private timer: ReturnType<typeof setTimeout> | undefined;

  readonly data = resource({
    params: () => {
      const work = this.work.work()?.id;
      return this.roots.notebookOpen() && work ? { work, tick: this.tick() } : undefined;
    },
    loader: ({ params }) => this.engine.notebook(params.work),
  });
  /** The last notebook read of the work, kept while it is read again, so that the page does not go away under her. */
  private readonly read = linkedSignal<{ work: string | undefined; value: Notebook | undefined }, Notebook | undefined>({
    source: () => ({ work: this.work.work()?.id, value: this.data.hasValue() ? this.data.value() : undefined }),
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
      const work = this.work.work()?.id;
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

  open(id: string | null): void {
    this.issue.set(null);
    this.selected.set(this.selected() === id ? null : id);
  }

  startEntry(kind: string | null): void {
    this.issue.set(null);
    this.creating.set(kind);
  }

  /** Opens the page of a kind with its new entry being started. */
  async showNewEntry(kind: string): Promise<void> {
    await this.work.openNotebook(null, kind);
    this.startEntry(kind);
  }

  /** Creates the entry and opens it. False when it could not be created. */
  async create(kind: string, title: string, about: string | null): Promise<boolean> {
    const work = this.work.work()?.id;
    if (!work || this.busy() || !title.trim()) return false;
    this.busy.set(true);
    this.issue.set(null);
    try {
      const made = await this.engine.createNotebookEntry(work, kind, title.trim(), about);
      this.creating.set(null);
      this.selected.set(made.id);
      this.reload();
      return true;
    } catch {
      this.issue.set('create');
      return false;
    } finally {
      this.busy.set(false);
    }
  }

  /** Says what was done, with the way back when there is one. */
  private say(text: string, undo: string | null): void {
    const act = undo ? (): void => void this.undo(undo) : null;
    this.announce({ text, icon: 'check', action: undo ? es.notebook.pages.undo : null, act });
  }

  private announce(notice: NotebookNotice): void {
    clearTimeout(this.timer);
    this.notice.set(notice);
    this.timer = setTimeout(() => this.notice.set(null), NOTICE);
  }

  /** Says that something was done, with no way back. */
  told(text: string): void {
    this.say(text, null);
  }

  /** Puts back what the last action changed; when the file changed since, says so and writes nothing. */
  private async undo(token: string): Promise<void> {
    const work = this.work.work()?.id;
    if (!work) return;
    try {
      await this.engine.takeBack(work, token);
      this.notice.set(null);
    } catch {
      this.say(es.notebook.pages.changedSince, null);
    }
    this.reload();
  }

  private async act(done: string, write: (work: string) => Promise<MarkedEntry>): Promise<NotebookEntry | null> {
    const work = this.work.work()?.id;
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
      const act = (): void => void this.keepConversation(id);
      this.announce({ text: notes.talkNotSaved, icon: 'info', action: notes.retry, act });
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
