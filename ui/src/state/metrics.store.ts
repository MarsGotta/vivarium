import { DestroyRef, Injectable, inject, resource, signal } from '@angular/core';
import { Engine } from '../engine/engine.service';
import { WorkStore } from './work.store';

@Injectable()
export class MetricsStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  readonly view = signal<'roots' | 'craft' | null>(null);
  readonly metrics = resource({
    params: () => this.view() ? this.work.work()?.id : undefined,
    loader: ({ params }) => this.engine.workMetrics(params, this.work.metricsDraft()),
  });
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

  /** Saves the words the author tracks; the part rows and Comprobar count them from the next read. */
  async setCrutchWords(words: readonly string[]): Promise<boolean> {
    try {
      await this.engine.crutchWords([...words]);
      this.metrics.reload();
      return true;
    } catch {
      return false;
    }
  }

  toggle(): void {
    this.view.update((current) => current ? null : 'roots');
  }
}
