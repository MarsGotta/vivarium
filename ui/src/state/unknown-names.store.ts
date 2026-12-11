import { Injectable, inject, signal } from '@angular/core';
import type { RootType, UnknownNameCard } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { EditorBridge } from './editor-bridge';
import { WorkStore } from './work.store';

/** The names the check found that look like a root's and are not one, and what the author does with each. */
@Injectable({ providedIn: 'root' })
export class UnknownNamesStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly bridge = inject(EditorBridge);
  readonly cards = signal<readonly UnknownNameCard[]>([]);
  readonly failed = signal(false);

  /** Reads the saved part again; the words the spelling check marks let a name repeated twice count. */
  async load(): Promise<void> {
    const work = this.work.work();
    const branch = this.work.current();
    if (!work || !branch) {
      this.show([]);
      return;
    }
    const flagged = this.bridge.editor?.spellingWords() ?? [];
    try {
      const cards = await this.engine.unknownNames(work.id, branch.id, flagged);
      if (this.work.current()?.id === branch.id) this.show(cards);
    } catch {
      this.show([]);
    }
  }

  clear(): void {
    this.show([]);
  }

  private show(cards: readonly UnknownNameCard[]): void {
    this.cards.set(cards);
    this.bridge.editor?.showUnknownNames(cards.map((card) => card.word));
  }

  /** «Alias de Iris»: the word becomes an alias of the root, written through the engine's store. */
  async addAlias(card: UnknownNameCard): Promise<void> {
    const work = this.work.work();
    if (!work || !card.rootId || this.work.roots.active()) return;
    this.failed.set(false);
    try {
      // The engine saves the root it holds open, so it reads this one first; the screen keeps showing the part.
      const root = await this.engine.openRoot(work.id, card.rootId);
      await this.engine.saveRoot(work.id, card.rootId, root.revision, { blocks: null, fields: [], records: [], aliases: [card.word] });
      this.work.roots.catalogue.reload();
      await this.load();
    } catch {
      this.failed.set(true);
    }
  }

  /** «Nueva raíz»: the new root's form opens with the word as its name. */
  newRoot(card: UnknownNameCard, kind: RootType): void {
    void this.work.enterRoots(() => {
      this.work.roots.prepare(kind, null);
      this.work.roots.name.set(card.word);
      return Promise.resolve();
    });
  }

  /** «Ignorar»: the card does not come back in this work. */
  async ignore(card: UnknownNameCard): Promise<void> {
    const work = this.work.work();
    if (!work) return;
    this.failed.set(false);
    try {
      await this.engine.ignoreSpelling(work.id, { kind: 'name', word: card.word });
      await this.load();
    } catch {
      this.failed.set(true);
    }
  }
}
