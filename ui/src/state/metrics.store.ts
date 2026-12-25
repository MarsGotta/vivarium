import { DestroyRef, Injectable, inject, resource, signal } from '@angular/core';
import type { AsideChange } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { WorkStore } from './work.store';

/** How long a count takes before the part being counted says so. */
const SLOW = 1_000;

@Injectable()
export class MetricsStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  readonly view = signal<'roots' | 'craft' | null>(null);
  readonly metrics = resource({
    params: () => this.view() ? this.work.work()?.id : undefined,
    loader: ({ params }) => this.count(params),
  });
  /** The part being counted again after she wrote in it, when the count takes long enough to be said. */
  readonly recounting = signal<string | null>(null);
  readonly health = resource({
    params: () => this.work.work()?.id,
    loader: ({ params }) => this.engine.projectHealth(params),
  });

  constructor() {
    // The branch and root files can also change outside the editor.
    const timer = window.setInterval(() => {
      this.health.reload();
      if (this.view()) this.metrics.reload();
    }, 2_000);
    inject(DestroyRef).onDestroy(() => window.clearInterval(timer));
  }

  private async count(work: string) {
    const draft = this.work.metricsDraft();
    const slow = draft ? window.setTimeout(() => this.recounting.set(draft.branchId), SLOW) : undefined;
    try {
      return await this.engine.workMetrics(work, draft);
    } finally {
      window.clearTimeout(slow);
      this.recounting.set(null);
    }
  }

  /** Sets something of Métricas aside, or takes it back, and counts again. */
  async setAside(change: AsideChange): Promise<boolean> {
    const work = this.work.work()?.id;
    if (!work) return false;
    try {
      await this.engine.setMetricsAside(work, change);
    } catch {
      return false;
    }
    this.metrics.reload();
    return true;
  }

  /**
   * Saves the words the author tracks; the part rows and Revisar count them from the next read. A word she adds is counted
   * again even if she had asked for it not to be.
   */
  async setCrutchWords(words: readonly string[]): Promise<boolean> {
    const before = this.metrics.hasValue() ? this.metrics.value().crutchWords : [];
    try {
      await this.engine.crutchWords([...words]);
      for (const word of words.filter((entry) => !before.includes(entry))) await this.setAside({ kind: 'word', word, on: false });
      this.metrics.reload();
      return true;
    } catch {
      return false;
    }
  }
}
