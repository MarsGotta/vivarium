import { Injectable, computed, inject, signal } from '@angular/core';
import { es, fill } from '../../copy/es';
import type { ComeIn, FolderOffer, PickedFolder } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { MigrationStore } from './migration.store';
import { SpaceStore } from '../library/space.store';
import { TreesStore } from '../library/trees.store';

/** «Añadir árbol»: the folders of the space that are not in the library, and what can be done with each (E80). */
@Injectable({ providedIn: 'root' })
export class AddTreeStore {
  private readonly engine = inject(Engine);
  private readonly space = inject(SpaceStore);
  private readonly trees = inject(TreesStore);
  private readonly migration = inject(MigrationStore);
  readonly shown = signal(false);
  /** Null while the space is being looked at. */
  readonly offers = signal<readonly FolderOffer[] | null>(null);
  readonly chosen = signal<string | null>(null);
  /** The folder the author picked somewhere else, until they say whether it is copied or moved. */
  readonly outside = signal<PickedFolder | null>(null);
  readonly how = signal<ComeIn>('copy');
  readonly busy = signal(false);
  readonly notice = signal<string | null>(null);
  readonly offer = computed(() => this.offers()?.find((offer) => offer.folder === this.chosen()) ?? null);
  private turn = 0;

  open(): void {
    this.shown.set(true);
    this.outside.set(null);
    this.notice.set(null);
    this.chosen.set(null);
    void this.look();
  }

  close(): void {
    this.turn += 1;
    this.shown.set(false);
    this.busy.set(false);
  }

  /** Looks at what the space holds. The first folder something can be done with is chosen. */
  async look(choose: string | null = null): Promise<void> {
    this.turn += 1;
    const turn = this.turn;
    this.offers.set(null);
    const offers = await this.engine.folderOffers().catch(() => null);
    if (turn !== this.turn) return;
    if (offers === null) this.notice.set(es.library.add.failed);
    this.offers.set(offers ?? []);
    this.chosen.set((choose ?? this.chosen()) ?? offers?.find((offer) => offer.can !== 'unknown')?.folder ?? null);
  }

  choose(offer: FolderOffer): void {
    if (offer.can === 'unknown' || this.busy()) return;
    this.notice.set(null);
    this.chosen.set(offer.folder);
  }

  /** A folder from anywhere on the computer: one of the space is chosen in the list, another asks how it comes in. */
  async pick(): Promise<void> {
    const folder = await this.engine.pickAuthorFolder().catch(() => null);
    if (!folder) return;
    this.notice.set(null);
    try {
      this.take(await this.engine.lookAtFolder(folder));
    } catch {
      this.notice.set(es.library.add.unreadable);
    }
  }

  private take(picked: PickedFolder): void {
    if (picked.known) this.notice.set(fill(es.library.add.known, { name: picked.offer.name }));
    else if (picked.outside) {
      this.how.set('copy');
      this.outside.set(picked);
    } else {
      const offers = this.offers() ?? [];
      if (!offers.some((offer) => offer.folder === picked.offer.folder)) this.offers.set([...offers, picked.offer]);
      this.chosen.set(picked.offer.can === 'unknown' ? this.chosen() : picked.offer.folder);
    }
  }

  stay(): void {
    this.outside.set(null);
    this.notice.set(null);
  }

  /** The folder comes into the space, copied or moved, and the author goes on with it as with any other. */
  async bring(folder: string): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.notice.set(null);
    try {
      const offer = await this.engine.bringFolder(folder, this.how());
      this.outside.set(null);
      await this.look(offer.can === 'unknown' ? null : offer.folder);
    } catch (error) {
      this.notice.set(error instanceof EngineError && error.code === 'folderTaken' ? es.library.add.taken : es.library.add.stuck);
    } finally {
      this.busy.set(false);
    }
  }

  /** What the main button does with the folder: it is added as it is, or the author sees first what becomes what. */
  async go(): Promise<void> {
    const offer = this.offer();
    if (!offer || this.busy()) return;
    if (offer.can === 'import') {
      this.close();
      await this.migration.bring(offer);
      return;
    }
    this.busy.set(true);
    this.notice.set(null);
    const before = new Set(this.titles().keys());
    try {
      this.space.apply(await this.engine.addTree(offer.folder));
      this.close();
      const added = [...this.titles()].find(([id]) => !before.has(id))?.[1] ?? offer.name;
      this.trees.say(fill(es.library.said.added, { title: added }), null);
    } catch {
      this.notice.set(es.library.add.failed);
    } finally {
      this.busy.set(false);
    }
  }

  private titles(): Map<string, string> {
    const status = this.space.status();
    return new Map(status?.kind === 'space' ? status.works.map((work) => [work.id, work.title]) : []);
  }
}
