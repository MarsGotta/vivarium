import { Injectable, inject, signal } from '@angular/core';
import type { SpaceStatus } from '../engine/bindings';
import { Engine } from '../engine/engine.service';

/** What was opened at launch: no folder, a folder that is not a space, or a space and its works. */
@Injectable({ providedIn: 'root' })
export class SpaceStore {
  private readonly engine = inject(Engine);
  readonly status = signal<SpaceStatus | null>(null);

  async load(): Promise<void> {
    try {
      this.status.set(await this.engine.spaceStatus());
    } catch {
      this.status.set({ kind: 'none' });
    }
  }
}
