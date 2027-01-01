import { Injectable, computed, inject } from '@angular/core';
import type { RootFieldEdit, RootSummary, RootView } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { mediaUrl } from '../../engine/media';
import { RootStore } from './root.store';
import { RootCatalogueStore } from './root-catalogue.store';
import { WorkStore } from '../writing/work.store';
import { EngineWritesStore } from '../writing/engine-writes.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** What a view of the roots inside a text reads and changes: the work's own roots, through the writes their pages use. */
@Injectable({ providedIn: 'root' })
export class RootsViewStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly writes = inject(EngineWritesStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly roots = inject(RootStore);
  private readonly rootList = inject(RootCatalogueStore);
  readonly workId = computed(() => this.openWork.id() ?? null);
  readonly catalogue = computed(() => (this.rootList.catalogue.hasValue() ? this.rootList.catalogue.value() : null));
  readonly failed = computed(() => this.rootList.catalogue.error() !== undefined);

  again(): void {
    this.rootList.catalogue.reload();
  }

  /** Each root as it reads now; none is opened. */
  read(workId: string, ids: readonly string[]): Promise<RootView[]> {
    return Promise.all(ids.map((id) => this.engine.peekRoot(workId, id)));
  }

  picture(root: RootSummary): string | null {
    const workId = this.workId();
    return workId && root.picture ? mediaUrl(workId, root.id, root.picture, 480) : null;
  }

  change(root: RootView, field: RootFieldEdit): Promise<boolean> {
    return this.roots.reviseFields(root.summary.id, root.revision, [field]);
  }

  move(root: RootSummary, groupId: string): Promise<boolean> {
    return this.writes.moveRootToGroup(root, groupId);
  }

  open(id: string): Promise<boolean> {
    return this.work.openMentionRoot(id);
  }
}
