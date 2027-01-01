import { DestroyRef, Injectable, computed, inject, resource, signal } from '@angular/core';
import type { AsideChange } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { listenTo } from '../../rules/listen-to';
import { EditorSessionStore } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';
import { CentreStore } from '../shell/centre.store';

/** How long a count takes before the part being counted says so. */
const SLOW = 1_000;

@Injectable()
export class MetricsStore {
  private readonly engine = inject(Engine);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly centre = inject(CentreStore);
  /** The page of Métricas in the centre, or null while it is not there. */
  readonly view = computed<'roots' | 'craft' | null>(() => {
    const view = this.centre.view();
    if (view === 'metrics-craft') return 'craft';
    return view === 'metrics-roots' ? 'roots' : null;
  });
  /** How many times the engine said that something changed: a reading that began before the last time is made again. */
  private changes = 0;
  readonly metrics = resource({
    params: () => this.view() ? this.openWork.id() : undefined,
    loader: ({ params, abortSignal }) => this.latest(() => this.count(params), abortSignal),
  });
  /** The part being counted again after she wrote in it, when the count takes long enough to be said. */
  readonly recounting = signal<string | null>(null);
  readonly health = resource({
    params: () => this.openWork.id(),
    loader: ({ params, abortSignal }) => this.latest(() => this.engine.projectHealth(params), abortSignal),
  });

  constructor() {
    const destroyed = inject(DestroyRef);
    void listenTo(destroyed, this.engine.onReadingsChanged, (work) => {
      if (work !== this.openWork.id()) return;
      this.again();
      if (this.view()) this.metrics.reload();
    });
    // What another program left unreadable is noticed a while after its file changed, and versions git refuses change no file.
    void listenTo(destroyed, this.engine.onOutsideFiles, () => this.again());
    void listenTo(destroyed, this.engine.onVersionsChanged, () => this.again());
  }

  private again(): void {
    this.changes += 1;
    this.health.reload();
  }

  /** Angular drops a reload asked during the first reading, so the reading itself starts over. */
  private async latest<T>(read: () => Promise<T>, abort: AbortSignal): Promise<T> {
    let before: number;
    let value: T;
    do {
      before = this.changes;
      value = await read();
    } while (before !== this.changes && !abort.aborted);
    return value;
  }

  private async count(work: string) {
    const draft = this.session.metricsDraft();
    const slow = draft ? window.setTimeout(() => this.recounting.set(draft.branchId), SLOW) : undefined;
    try {
      return await this.engine.workMetrics(work, draft);
    } finally {
      window.clearTimeout(slow);
      this.recounting.set(null);
    }
  }

  /** One of its two pages takes the centre: a tab, or the card of the review that leads to how she writes. */
  look(page: 'roots' | 'craft'): void {
    this.centre.show(page === 'craft' ? 'metrics-craft' : 'metrics-roots');
  }

  /** Sets something of Métricas aside, or takes it back, and counts again. */
  async setAside(change: AsideChange): Promise<boolean> {
    const work = this.openWork.id();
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
