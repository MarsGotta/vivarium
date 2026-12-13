import { Injectable, computed, inject, resource, signal } from '@angular/core';
import type { NotebookEdit, NotebookEntry } from '../engine/bindings';
import { EngineError } from '../engine/client';
import { Engine } from '../engine/engine.service';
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

  async create(kind: string, title: string, about: string | null): Promise<void> {
    const work = this.work.work()?.id;
    if (!work || this.busy() || !title.trim()) return;
    this.busy.set(true);
    this.issue.set(null);
    try {
      const made = await this.engine.createNotebookEntry(work, kind, title.trim(), about);
      this.creating.set(null);
      this.selected.set(made.id);
      this.reload();
    } catch {
      this.issue.set('create');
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
