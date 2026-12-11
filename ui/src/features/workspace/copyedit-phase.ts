import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiProgress } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { CopyeditStore } from '../../state/copyedit.store';
import { WorkStore } from '../../state/work.store';

/** The check's third phase, as Comprobar.dc.html draws it: «3 · Corrección», waiting, running or done. */
@Component({
  selector: 'vv-copyedit-phase',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiProgress],
  templateUrl: './copyedit-phase.html',
  styleUrl: './check-panel.css',
  host: { class: 'vv-phase' },
})
export class CopyeditPhase {
  protected readonly copyedit = inject(CopyeditStore);
  private readonly store = inject(WorkStore);
  protected readonly copy = es.copyedit;
  protected readonly waiting = computed(() => this.copyedit.phase() === 'waiting');
  /** What the pass says in its present state. */
  protected readonly line = computed(() => {
    const { copy } = this;
    const count = this.copyedit.count();
    switch (this.copyedit.phase()) {
      case 'waiting': return copy.body;
      case 'running': return copy.reading;
      case 'done': return count === 0 ? copy.clear : count === 1 ? copy.count.one : fill(copy.count.many, { n: String(count) });
      case 'noAi': return copy.noAi;
      case 'limit': return copy.limit;
      case 'error': return copy.failed;
    }
  });
  /** Whether the author can start it: not while it runs or after it finished. */
  protected readonly offered = computed(() => ['waiting', 'error', 'limit'].includes(this.copyedit.phase()));

  protected start(): void {
    const work = this.store.work();
    const loaded = this.store.loaded();
    if (work && loaded) void this.copyedit.start(work.id, loaded);
  }
}
