import { Injectable, inject, signal } from '@angular/core';
import type { RootType, UnknownNameCard } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { EditorBridge } from '../writing/editor-bridge';
import { RootStore } from '../roots/root.store';
import { NewRootStore } from '../roots/new-root.store';
import { WorkStore } from '../writing/work.store';
import { EditorSessionStore } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** The names the check found that look like a root's and are not one, and what the author does with each. */
@Injectable({ providedIn: 'root' })
export class UnknownNamesStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly form = inject(NewRootStore);
  private readonly bridge = inject(EditorBridge);
  readonly cards = signal<readonly UnknownNameCard[]>([]);
  readonly failed = signal(false);

  /** Reads the saved part again; the words the spelling check marks let a name repeated twice count. */
  async load(): Promise<void> {
    const work = this.openWork.work();
    const branch = this.session.current();
    if (!work || !branch) {
      this.show([]);
      return;
    }
    const flagged = this.bridge.editor?.spelling.words() ?? [];
    try {
      const cards = await this.engine.unknownNames(work.id, branch.id, flagged);
      if (this.session.current()?.id === branch.id) this.show(cards);
    } catch {
      this.show([]);
    }
  }

  clear(): void {
    this.show([]);
  }

  private show(cards: readonly UnknownNameCard[]): void {
    this.cards.set(cards);
    this.bridge.editor?.spelling.showUnknownNames(cards.map((card) => card.word));
  }

  /** «Alias de Iris»: the word becomes an alias of the root, written through the engine's store. */
  async addAlias(card: UnknownNameCard): Promise<void> {
    const work = this.openWork.work();
    if (!work || !card.rootId || this.roots.active()) return;
    this.failed.set(false);
    try {
      const root = await this.engine.peekRoot(work.id, card.rootId);
      await this.engine.saveRoot(work.id, card.rootId, root.revision, { blocks: null, fields: [], records: [], aliases: [card.word] });
      await this.load();
    } catch {
      this.failed.set(true);
    }
  }

  /** «Nueva raíz»: the new root's form opens with the word as its name. */
  newRoot(card: UnknownNameCard, kind: RootType): void {
    void this.work.enterRoots(() => {
      this.form.prepare(kind, null, card.word);
      return Promise.resolve();
    });
  }

  /** «Ignorar»: the card does not come back in this work. */
  async ignore(card: UnknownNameCard): Promise<void> {
    const work = this.openWork.work();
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
