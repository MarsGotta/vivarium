import { Injectable, inject, signal } from '@angular/core';
import type { StoryWarning } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { EditorSessionStore } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** What the scenes of the open part do not agree about in the story's time and in who knows what. */
@Injectable({ providedIn: 'root' })
export class StoryWarningsStore {
  private readonly engine = inject(Engine);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private reads = 0;
  readonly warnings = signal<readonly StoryWarning[]>([]);
  readonly failed = signal(false);

  /** Reads the saved part's warnings again. */
  async load(): Promise<void> {
    const work = this.openWork.work();
    const branch = this.session.current();
    const read = (this.reads += 1);
    if (!work || !branch) {
      this.warnings.set([]);
      return;
    }
    this.failed.set(false);
    try {
      const found = await this.engine.storyWarnings(work.id, branch.id);
      if (read === this.reads && this.session.current()?.id === branch.id) this.warnings.set(found);
    } catch {
      if (read === this.reads) {
        this.warnings.set([]);
        this.failed.set(true);
      }
    }
  }

  clear(): void {
    this.reads += 1;
    this.warnings.set([]);
    this.failed.set(false);
  }
}
