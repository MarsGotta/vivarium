import { DestroyRef, Injectable, effect, inject, signal, untracked } from '@angular/core';
import type { StoryFunctions, StorySetups } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { listenTo } from '../../rules/listen-to';
import { EditorSessionStore } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

/**
 * What the story's checks say about the open work: what each character moves part by part, and what the
 * story plants and pays. The engine reads it from the author's files; this only mirrors it, and reads it
 * again when the work or the open part changes.
 */
@Injectable({ providedIn: 'root' })
export class StoryChecksStore {
  private readonly engine = inject(Engine);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private reads = 0;
  readonly functions = signal<StoryFunctions | null>(null);
  readonly setups = signal<StorySetups | null>(null);
  private watchers = 0;

  constructor() {
    effect(() => {
      const id = this.openWork.id();
      this.session.loaded();
      untracked(() => void this.refresh(id));
    });
    void listenTo(inject(DestroyRef), this.engine.onReadingsChanged, (work) => {
      if (this.watchers > 0 && work === this.openWork.id()) void this.refresh(work);
    });
  }

  /**
   * Keeps what the story's checks say fresh while something that shows it is on screen: the engine says when the
   * author's files changed, in the app or outside it.
   */
  watch(owner: DestroyRef): void {
    this.watchers += 1;
    void this.refresh();
    owner.onDestroy(() => (this.watchers -= 1));
  }

  /** Reads the work's function and setups again. */
  async refresh(workId = this.openWork.id()): Promise<void> {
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
