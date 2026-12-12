import { DestroyRef, Injectable, effect, inject, signal, untracked } from '@angular/core';
import type { StoryFunctions, StorySetups } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { WorkStore } from './work.store';

/**
 * What the story's checks say about the open work: what each character moves part by part, and what the
 * story plants and pays. The engine reads it from the author's files; this only mirrors it, and reads it
 * again when the work or the open part changes.
 */
@Injectable({ providedIn: 'root' })
export class StoryChecksStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private reads = 0;
  readonly functions = signal<StoryFunctions | null>(null);
  readonly setups = signal<StorySetups | null>(null);
  private watchers = 0;
  private timer: number | undefined;

  constructor() {
    effect(() => {
      const id = this.work.work()?.id;
      this.work.loaded();
      untracked(() => void this.refresh(id));
    });
  }

  /**
   * Keeps what the story's checks say fresh while something that shows it is on screen: the author's files can
   * change outside the editor, and the metrics read them again the same way.
   */
  watch(owner: DestroyRef): void {
    this.watchers += 1;
    void this.refresh();
    this.timer ??= window.setInterval(() => void this.refresh(), 2_000);
    owner.onDestroy(() => {
      this.watchers -= 1;
      if (this.watchers === 0 && this.timer !== undefined) {
        window.clearInterval(this.timer);
        this.timer = undefined;
      }
    });
  }

  /** Reads the work's function and setups again. */
  async refresh(workId = this.work.work()?.id): Promise<void> {
    if (!workId) {
      this.functions.set(null);
      this.setups.set(null);
      return;
    }
    const read = (this.reads += 1);
    const [functions, setups] = await Promise.all([
      this.engine.storyFunctions(workId).catch(() => null),
      this.engine.storySetups(workId).catch(() => null),
    ]);
    if (read !== this.reads) return;
    this.functions.set(functions);
    this.setups.set(setups);
  }
}
