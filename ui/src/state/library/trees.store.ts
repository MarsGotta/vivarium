import { Injectable, inject, signal } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { LibraryOrder, SpaceStatus, TreeDraft, TreeReply, TreeState, WorkSummary } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { SpaceStore } from './space.store';
import { Notices } from '../base/notices.store';

/** A tree the author asked to eliminate: the question, the wait, and why it did not go. */
export interface Removal {
  readonly work: WorkSummary;
  readonly going: boolean;
  readonly stayed: string | null;
}

/** A change to a tree: how it was, how it is shown while it is written, and how it is taken back. */
interface Change {
  readonly from: WorkSummary;
  readonly to: WorkSummary;
  readonly said: string;
  readonly act: () => Promise<SpaceStatus>;
  readonly back: () => Promise<SpaceStatus>;
}

/** What the author does with whole trees from the library: what each is at, its name, putting it away and the Trash. */
@Injectable({ providedIn: 'root' })
export class TreesStore {
  private readonly engine = inject(Engine);
  private readonly space = inject(SpaceStore);
  readonly order = signal<LibraryOrder>('recent');
  /** Whether the author is looking at the trees that were put away. */
  readonly archived = signal(false);
  /** The tree whose name is being changed. */
  readonly renaming = signal<string | null>(null);
  readonly removal = signal<Removal | null>(null);
  private readonly notices = inject(Notices);
  /** The author's clock, in seconds, for «Abierto hoy». */
  readonly now = signal(0);
  private last: Promise<unknown> = Promise.resolve();
  private arranged = 0;
  private keeping: Promise<unknown> = Promise.resolve();

  async load(): Promise<void> {
    this.now.set(await this.engine.clockNow().catch(() => Math.floor(Date.now() / 1000)));
    const chosen = this.arranged;
    const kept = await this.engine.libraryOrder(null).catch(() => null);
    // The author may have chosen an order while the kept one was read: theirs stays.
    if (kept !== null && chosen === this.arranged) this.order.set(kept);
  }

  /** The order is shown at once; if it could not be kept, it lasts until the app closes. One is kept after the other: the last wins. */
  arrange(order: LibraryOrder): void {
    this.arranged += 1;
    this.order.set(order);
    this.keeping = this.keeping.then(() => this.engine.libraryOrder(order)).catch(() => undefined);
  }

  setState(work: WorkSummary, state: TreeState): Promise<void> {
    if (work.state === state) return Promise.resolve();
    const copy = es.library;
    return this.change({
      from: work,
      to: { ...work, state, begun: false },
      said: fill(copy.said.state, { title: work.title, state: copy.states[state].name.toLocaleLowerCase('es') }),
      act: () => this.engine.setTreeState(work.id, state),
      back: () => this.engine.setTreeState(work.id, work.state),
    });
  }

  archive(work: WorkSummary): Promise<void> {
    this.removal.set(null);
    return this.change({
      from: work,
      to: { ...work, archived: true },
      said: fill(es.library.said.archived, { title: work.title }),
      act: () => this.engine.archiveTree(work.id, true, null),
      back: () => this.engine.archiveTree(work.id, false, null),
    });
  }

  recover(work: WorkSummary): Promise<void> {
    return this.change({
      from: work,
      to: { ...work, archived: false, archivedOn: null },
      said: fill(es.library.said.recovered, { title: work.title }),
      act: () => this.engine.archiveTree(work.id, false, null),
      back: () => this.engine.archiveTree(work.id, true, work.archivedOn),
    });
  }

  /** Says whether the name was saved: until it is, the field stays open with what was typed. */
  async rename(work: WorkSummary, name: string): Promise<boolean> {
    try {
      this.space.apply(await this.engine.renameTree(work.id, name));
      return true;
    } catch {
      return false;
    }
  }

  ask(work: WorkSummary): void {
    this.removal.set({ work, going: false, stayed: null });
  }

  keep(): void {
    this.removal.set(null);
  }

  /** The author confirmed it: the folder goes whole to the Trash, or it stays and the reason is said. */
  async remove(): Promise<void> {
    const asked = this.removal();
    if (!asked || asked.going) return;
    this.removal.set({ work: asked.work, going: true, stayed: null });
    try {
      this.space.apply(await this.engine.trashTree(asked.work.id));
      this.removal.set(null);
      this.say(fill(es.library.said.trashed, { title: asked.work.title }), () => this.putBack(asked.work));
    } catch (error) {
      const copy = es.library.removal;
      this.removal.set({ work: asked.work, going: false, stayed: error instanceof EngineError && error.code === 'busy' ? copy.working : copy.held });
      void this.space.load();
    }
  }

  /** What she and the AI said of a tree that is not one yet goes on. */
  discuss(draft: TreeDraft, question: string): Promise<TreeReply> {
    return this.engine.discussTree(draft, question);
  }

  stopReply(): Promise<void> {
    return this.engine.stopTreeReply();
  }

  saveDraft(draft: TreeDraft): Promise<void> {
    return this.engine.saveTreeDraft(draft);
  }

  discardDraft(id: string): Promise<void> {
    return this.engine.discardTreeDraft(id);
  }

  async create(draft: TreeDraft): Promise<void> {
    const made = await this.engine.createTree(draft);
    this.space.apply(made.library);
    this.space.versionPending.set(made.versionPending);
  }

  /** A tree whose folder is not where it was: the one she chose takes its place. */
  locate(id: string, folder: string): Promise<void> {
    return this.engine.locateMissingWork(id, folder);
  }

  forget(id: string): Promise<void> {
    return this.engine.forgetMissingWork(id);
  }

  reveal(work: WorkSummary): void {
    this.engine.revealInFinder({ kind: 'work', workId: work.id }).catch(() => this.notices.say({ text: es.settings.revealFailed }));
  }

  /** Says what was done, with the way back when there is one. */
  say(text: string, undo: (() => Promise<void>) | null): void {
    const action = undo ? { label: es.library.undo, run: () => void undo() } : null;
    this.notices.say({ text, icon: 'check', action });
  }

  /** The library shows the change at once and says it, with the way back; if it could not be written, the tree goes back to what it was. */
  private change({ from, to, said, act, back }: Change): Promise<void> {
    this.space.patch(to);
    const written = this.write(act, from);
    this.say(said, async () => {
      if (!(await written)) return;
      this.space.patch(from);
      await this.write(back, to);
    });
    return written.then(() => undefined);
  }

  /** Changes are written one after another. One that could not be is said; how the library stands is read again once none is left. */
  private async write(act: () => Promise<SpaceStatus>, before: WorkSummary): Promise<boolean> {
    const previous = this.last;
    const turn = this.space.write(() => previous.then(act));
    this.last = turn;
    const status = await turn;
    if (!status) {
      this.notices.say({ text: fill(es.library.said.failed, { title: before.title }) });
      if (!this.space.writing) {
        this.space.patch(before);
        void this.space.load();
      }
    }
    return status !== null;
  }

  private async putBack(work: WorkSummary): Promise<void> {
    try {
      this.space.apply(await this.engine.restoreTrashedTree());
    } catch {
      this.notices.say({ text: fill(es.library.said.notBack, { title: work.title }) });
    }
  }
}
