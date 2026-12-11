import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiAlert, KiButton } from '@kimen/angular';
import { es } from '../../copy/es';
import { Engine } from '../../engine/engine.service';
import { ConsistencyStore } from '../../state/consistency.store';

/**
 * EstadosRevision's «Esta vez redacta y revisa el mismo modelo»: why Claude did the consistency check too, with the
 * way to connect Codex again when that is the cause.
 */
@Component({
  selector: 'vv-same-model-notice',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiAlert, KiButton],
  template: `
    @if (notice(); as same) {
      <ki-alert tone="neutral" [heading]="copy.sameModel">{{ same.body }}
        @if (same.action) {
          <ki-button slot="actions" variant="secondary" size="sm" (click)="connect()">{{ same.action }}</ki-button>
        }
      </ki-alert>
    }
  `,
  host: { style: 'display: contents' },
})
export class SameModelNotice {
  private readonly consistency = inject(ConsistencyStore);
  private readonly engine = inject(Engine);
  protected readonly copy = es.consistency;
  protected readonly notice = computed(() => {
    const reason = this.consistency.sameModel();
    if (!reason) return null;
    const action = reason === 'codexOff' ? this.copy.connectCodex : reason === 'codexExpired' ? this.copy.reconnectCodex : null;
    return { body: this.copy.sameModelBody[reason], action };
  });

  protected connect(): void {
    void this.engine.openSettings();
  }
}
