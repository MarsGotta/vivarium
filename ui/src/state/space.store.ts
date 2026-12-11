import { Injectable, inject, signal } from '@angular/core';
import type { SpaceStatus } from '../engine/bindings';
import { Engine } from '../engine/engine.service';

/** What was opened at launch: no folder, a folder that is not a space, or a space and its works. */
@Injectable({ providedIn: 'root' })
export class SpaceStore {
  private readonly engine = inject(Engine);
  readonly status = signal<SpaceStatus | null>(null);

  readonly versionPending = signal(false);
  private loadId = 0;

  apply(status: SpaceStatus): void {
    this.loadId += 1;
    this.status.set(status);
  }

  private pending: Promise<void> | null = null;

  load(): Promise<void> {
    this.pending ??= this.fetch().finally(() => { this.pending = null; });
    return this.pending;
  }

  private async fetch(): Promise<void> {
    const id = this.loadId;
    try {
      const status = await this.engine.spaceStatus();
      if (id === this.loadId) this.status.set(status);
    } catch {
      if (id === this.loadId && this.status() === null) this.status.set({ kind: 'none' });
    }
  }
}
