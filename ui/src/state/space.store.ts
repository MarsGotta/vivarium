import { Injectable, inject, signal } from '@angular/core';
import type { SpaceStatus } from '../engine/bindings';
import { es } from '../copy/es';
import { Engine } from '../engine/engine.service';

/** What was opened at launch: no folder, a folder that is not a space, or a space and its works. */
@Injectable({ providedIn: 'root' })
export class SpaceStore {
  private readonly engine = inject(Engine);
  readonly status = signal<SpaceStatus | null>(null);

  /** Asks the Mac for a folder and opens it as the author space; nothing changes when the author cancels. */
  async choose(): Promise<void> {
    try {
      this.status.set(await this.engine.chooseSpace(es.firstStart.prompt));
    } catch {
      // The chooser could not be shown: the screen stays as it was and the author may try again.
    }
  }

  async load(): Promise<void> {
    try {
      this.status.set(await this.engine.spaceStatus());
    } catch {
      this.status.set({ kind: 'none' });
    }
  }
}
