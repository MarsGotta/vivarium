import { Injectable, computed, inject } from '@angular/core';
import type { RootFieldEdit, RootSummary, RootView } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { mediaUrl } from '../engine/media';
import { RootStore } from './root.store';
import { WorkStore } from './work.store';

/** What a view of the roots inside a text reads and changes: the work's own roots, through the writes their pages use. */
@Injectable({ providedIn: 'root' })
export class RootsViewStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly roots = inject(RootStore);
  readonly workId = computed(() => this.work.work()?.id ?? null);
  readonly catalogue = computed(() => (this.roots.catalogue.hasValue() ? this.roots.catalogue.value() : null));
  readonly failed = computed(() => this.roots.catalogue.error() !== undefined);

  again(): void {
    this.roots.catalogue.reload();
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

  move(root: RootSummary, groupId: string): Promise<void> {
    return this.work.moveRootToGroup(root, groupId);
  }

  open(id: string): Promise<void> {
    return this.work.openMentionRoot(id);
  }
}
