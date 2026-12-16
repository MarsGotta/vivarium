import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiProgress } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import { ConnectionsStore } from '../../state/connections.store';
import { CopyeditStore } from '../../state/copyedit.store';
import { WorkStore } from '../../state/work.store';

/** The check's third phase, as Comprobar.dc.html draws it: «3 · Corrección», waiting, running or done. */
@Component({
  selector: 'vv-copyedit-phase',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiProgress],
  templateUrl: './copyedit-phase.html',
  // An unavailable «Pasar la corrección» (no AI, or another pass running) keeps its words at 4.5:1, in the third ink, as the
  // bar's AI actions do (decisions-11).
  styles: ':host { display: flex; } .push { margin-left: auto; } ki-button { --ki-button-quaternary-neutral-disabled-fg: var(--vv-ink-3); }',
  host: { class: 'vv-sec' },
})
export class CopyeditPhase {
  protected readonly copyedit = inject(CopyeditStore);
  private readonly store = inject(WorkStore);
  protected readonly copy = es.copyedit;
  private readonly connected = inject(ConnectionsStore).anyConnected;
  /** With no AI connected, the pass has not run: it says in one line what it needs, and offers nothing. */
  protected readonly phase = computed(() => this.copyedit.phase() === 'waiting' && !this.connected() ? 'noAi' : this.copyedit.phase());
  /** What the pass says in its present state. */
  protected readonly line = computed(() => {
    const { copy } = this;
    const count = this.copyedit.count();
    switch (this.phase()) {
      case 'waiting': return copy.body;
      case 'running': return copy.reading;
      case 'done': return count === 0 ? copy.clear : count === 1 ? copy.count.one : fill(copy.count.many, { n: String(count) });
      case 'noAi': return copy.body;
      case 'limit': return copy.limit;
      case 'error': return copy.failed;
    }
  });
  /** Whether the author can start it: not while it runs or after it finished. */
  protected readonly offered = computed(() => ['waiting', 'noAi', 'error', 'limit'].includes(this.phase()));

  protected start(): void {
    const work = this.store.work();
    const loaded = this.store.loaded();
    if (work && loaded) void this.copyedit.start(work.id, loaded);
  }
}
