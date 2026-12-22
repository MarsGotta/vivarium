import { Injectable, computed, inject, resource, signal } from '@angular/core';
import type { NotebookEdit, NotebookEntry, RetiredPlace } from '../engine/bindings';
import { EngineError } from '../engine/client';
import { Engine } from '../engine/engine.service';
import { type DecisionFilter, type Standing, needsSearch, placesTelling, standingOf } from '../rules/notebook';
import { RootStore } from './root.store';
import { WorkStore } from './work.store';

/** What went wrong with the last thing the author did in the Cuaderno. */
export type NotebookIssue = 'create' | 'save' | 'conflict';

/** The Cuaderno: the work's notebook as the engine reads it, the entry open and the one being started. */
@Injectable({ providedIn: 'root' })
export class NotebookStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly roots = inject(RootStore);
  private readonly tick = signal(0);

  /** The entry that is open, by its id. */
  readonly selected = signal<string | null>(null);
  /** The kind a new entry is being started for. */
  readonly creating = signal<string | null>(null);
  readonly busy = signal(false);
  readonly issue = signal<NotebookIssue | null>(null);

  readonly data = resource({
    params: () => {
      const work = this.work.work()?.id;
      return this.roots.notebookOpen() && work ? { work, tick: this.tick() } : undefined;
    },
    loader: ({ params }) => this.engine.notebook(params.work),
  });
  readonly sections = computed(() => (this.data.hasValue() ? this.data.value().sections : []));
  /** The section the page is about, when it is about one; the others are left for their own pages. */
  readonly section = this.roots.notebookSection;
  readonly shown = computed(() => {
    const only = this.section();
    return only ? this.sections().filter((section) => section.kind === only) : this.sections();
  });
  /** What the decisions are narrowed to. */
  readonly filter = signal<DecisionFilter>('all');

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

  /** Saves the author's changes to an entry. Gives the entry as saved, or nothing when it could not be. */
  async save(entry: NotebookEntry, edit: NotebookEdit): Promise<NotebookEntry | null> {
    const work = this.work.work()?.id;
    if (!work || this.busy()) return null;
    this.busy.set(true);
    this.issue.set(null);
    try {
      const saved = await this.engine.saveNotebookEntry(work, entry.id, entry.revision, edit);
      this.reload();
      return saved;
    } catch (error) {
      this.issue.set(error instanceof EngineError && error.code === 'externalEditConflict' ? 'conflict' : 'save');
      return null;
    } finally {
      this.busy.set(false);
    }
  }
}
