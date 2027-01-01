import { Injectable, computed, inject, signal } from '@angular/core';
import type { SpaceChoice, SpaceStatus, WorkSummary } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';

/** What was opened at launch: no folder, a folder that is not a space, or a space and its works. */
@Injectable({ providedIn: 'root' })
export class SpaceStore {
  private readonly engine = inject(Engine);
  readonly status = signal<SpaceStatus | null>(null);
  /** The folder of the space she is in; empty while there is none. */
  readonly folder = computed(() => {
    const status = this.status();
    return status?.kind === 'space' ? status.path : '';
  });

  readonly versionPending = signal(false);
  private loadId = 0;
  private writes = 0;

  /**
   * Writes a change the library already shows. While one is on its way, what is read of the folder may be from before it, so
   * only the answer to the last one says how the library stands. Null when it could not be written.
   */
  async write(change: () => Promise<SpaceStatus>): Promise<SpaceStatus | null> {
    this.writes += 1;
    const status = await change().catch(() => null);
    this.writes -= 1;
    if (status && this.writes === 0) this.apply(status);
    return status;
  }

  /** Whether a change is still on its way. */
  get writing(): boolean {
    return this.writes > 0;
  }

  apply(status: SpaceStatus): void {
    this.loadId += 1;
    this.status.set(status);
  }

  /** Shows a tree as the author has just left it, while the engine writes it. */
  patch(work: WorkSummary): void {
    const status = this.status();
    if (status?.kind !== 'space') return;
    this.apply({ ...status, works: status.works.map((other) => (other.id === work.id ? work : other)) });
  }

  /** The system's own question for a folder. Null when she closes it. */
  pickFolder(): Promise<string | null> {
    return this.engine.pickAuthorFolder();
  }

  /** Opens the space of a folder, or makes one there. */
  async choose(choice: SpaceChoice): Promise<void> {
    this.apply(await this.engine.chooseSpace(choice));
  }

  /** Makes the plain folder the app was opened on a space, once she allowed it. */
  async createHere(): Promise<void> {
    this.apply(await this.engine.createSpaceHere());
  }

  /** The author allowed versions: the engine starts them and says how the space stands now. */
  async startVersions(): Promise<void> {
    this.apply(await this.engine.startVersions());
  }

  /** The author said «Ahora no»: the engine keeps that in the space's settings. */
  async declineVersions(): Promise<void> {
    this.apply(await this.engine.declineVersions());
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
      if (id === this.loadId && !this.writing) this.status.set(status);
    } catch {
      if (id === this.loadId && this.status() === null) this.status.set({ kind: 'none' });
    }
  }
}
