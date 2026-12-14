import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { KiButton, KiProgress } from '@kimen/angular';
import { es } from '../../copy/es';
import { ConnectionsStore } from '../../state/connections.store';
import { ConsistencyStore } from '../../state/consistency.store';
import { NormStore } from '../../state/norm.store';
import { ConsistencyFinding } from './consistency-finding';
import { SameModelNotice } from './same-model-notice';
import type { Comment } from '../../engine/bindings';

/** The check's second phase, «2 · Consistencia»: the AI reads the part against what was published, when the author asks. */
@Component({
  selector: 'vv-check-consistency',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [ConsistencyFinding, KiButton, KiProgress, SameModelNotice],
  templateUrl: './check-consistency.html',
  styleUrl: './check-sections.css',
  host: { class: 'vv-sec' },
})
export class CheckConsistency {
  /** The continuity comments this run found and the part still holds. */
  readonly findings = input.required<readonly Comment[]>();
  protected readonly consistencyCopy = es.consistency;
  protected readonly consistency = inject(ConsistencyStore);
  private readonly norm = inject(NormStore);
  private readonly connections = inject(ConnectionsStore);
  protected readonly aiConnected = this.connections.anyConnected;
  /** No pass has run on this part, or it could not start for want of an AI: the section offers to start it, or to connect one. */
  protected readonly consistencyIdle = computed(() => {
    const run = this.consistency.result();
    return !run || run.stage === 'missing';
  });
  protected readonly consistencyNotice = computed(() => {
    const run = this.consistency.result();
    if (run?.stage === 'integrityError') return this.consistencyCopy.integrity;
    if (run?.stage === 'cancelled') return this.consistencyCopy.cancelled;
    if (run?.stage === 'done' || this.consistency.busy() || !run || run.stage === 'missing') return null;
    return this.consistencyCopy.failed;
  });

  /** «Comprobar la consistencia» starts the pass; with no AI connected the button leads to the connections. */
  protected connectOrCheck(): void {
    if (this.aiConnected()) void this.norm.checkConsistency();
    else this.connections.open();
  }
}
