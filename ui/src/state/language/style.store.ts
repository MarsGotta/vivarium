import { Injectable, inject, signal } from '@angular/core';
import type { StyleReport } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { EditorSessionStore } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** What the checked part says against the author's caps, its work's dialect and what the work repeats. */
@Injectable({ providedIn: 'root' })
export class StyleStore {
  private readonly engine = inject(Engine);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  readonly report = signal<StyleReport | null>(null);

  /** Reads the saved part again, after each check of it. */
  async load(): Promise<void> {
    const work = this.openWork.work();
    const branch = this.session.current();
    if (!work || !branch) {
      this.report.set(null);
      return;
    }
    try {
      const report = await this.engine.styleReport(work.id, branch.id);
      if (this.session.current()?.id === branch.id) this.report.set(report);
    } catch {
      this.report.set(null);
    }
  }

  clear(): void {
    this.report.set(null);
  }
}
