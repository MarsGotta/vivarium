import { ChangeDetectionStrategy, Component, computed, DestroyRef, inject, output, signal } from '@angular/core';
import { KiButton, KiStatus } from '@kimen/angular';
import { es, fill } from '../../copy/es';
import type { PlaceKind } from '../../engine/bindings';
import { describeFinding, fixOfFinding } from '../../rules/health';
import { ConnectionsStore } from '../../state/connections.store';
import { DictationStore } from '../../state/dictation.store';
import { HealthStore } from '../../state/health.store';
import { MetricsStore } from '../../state/metrics.store';
import { WorkStore } from '../../state/work.store';
import { Engine } from '../../engine/engine.service';

@Component({
  selector: 'vv-project-health',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiStatus],
  templateUrl: './project-health.html',
  styleUrl: './project-health.css',
})
export class ProjectHealth {
  readonly openRoot = output<string>();
  /** A place the Settings window asked for: a part, a document or a note of the notebook. */
  readonly openPlace = output<{ kind: PlaceKind; id: string }>();
  private readonly store = inject(MetricsStore);
  private readonly live = inject(HealthStore);
  private readonly work = inject(WorkStore);
  private readonly connections = inject(ConnectionsStore);
  private readonly dictation = inject(DictationStore);
  private readonly engine = inject(Engine);
  private readonly destroyRef = inject(DestroyRef);
  protected readonly copy = es.health;
  protected readonly open = signal(false);
  // The work's files first, then what the connections and the dictation model say.
  protected readonly findings = computed(() => this.store.health.hasValue() ? [...this.store.health.value(), ...(this.live.live.hasValue() ? this.live.live.value() : [])] : null);
  protected readonly failed = computed(() => !!this.store.health.error());
  protected readonly label = computed(() => {
    const findings = this.findings();
    if (!findings) return this.failed() ? this.copy.unavailable : this.copy.loading;
    if (findings.length === 0) return this.copy.healthy;
    return findings.length === 1 ? this.copy.one : fill(this.copy.many, { count: String(findings.length) });
  });

  constructor() {
    // A fix asked for in the Settings window opens the root here, in the window that has the work.
    void this.engine.onOpenRootRequest(({ workId, rootId }) => {
      if (workId === this.work.work()?.id) this.openRoot.emit(rootId);
    }).then((stop) => this.destroyRef.onDestroy(stop));
    void this.engine.onOpenPlaceRequest(({ workId, kind, id }) => {
      if (workId === this.work.work()?.id) this.openPlace.emit({ kind, id });
    }).then((stop) => this.destroyRef.onDestroy(stop));
  }

  /** The connections are put right on their own screen. */
  protected reconnect(): void {
    this.connections.open();
  }

  protected download(): void {
    this.dictation.download();
  }

  protected async rebuild(): Promise<void> {
    const id = this.work.work()?.id;
    if (id) await this.engine.rebuildIndex(id).catch(() => undefined);
    this.store.health.reload();
  }

  protected readonly description = describeFinding;
  protected readonly detail = fixOfFinding;
}
