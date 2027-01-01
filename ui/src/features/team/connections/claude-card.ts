import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiCard, KiIcon, KiProgress, KiStatus } from '@kimen/angular';
import { es } from '../../../copy/es';
import { ConnectionsStore } from '../../../state/team/connections.store';

@Component({
  selector: 'vv-claude-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiCard, KiIcon, KiProgress, KiStatus],
  templateUrl: './claude-card.html',
  styleUrl: './connection-card.css',
})
export class ClaudeCard {
  protected readonly store = inject(ConnectionsStore);
  protected readonly copy = es.connections;
  protected readonly account = computed(() => {
    const status = this.store.connection();
    return status?.kind === 'connected' && status.account ? `${this.copy.connected} · ${status.account}` : this.copy.connected;
  });
  protected readonly detail = computed<{ status: string; body: string; tone: 'neutral' | 'warning' | 'danger' | 'info'; primary?: string } | null>(() => {
    switch (this.store.state()) {
      case 'missing': return { status: this.copy.missing, body: this.copy.missingBody, tone: 'neutral', primary: this.copy.install } as const;
      case 'outdated': return { status: this.copy.outdated, body: this.copy.outdatedBody, tone: 'warning', primary: this.copy.update } as const;
      case 'error': return { status: this.copy.unavailable, body: this.copy.unavailableBody, tone: 'danger' } as const;
      case 'connecting': return { status: this.copy.connecting, body: this.copy.connectingBody, tone: 'info' } as const;
      default: return null;
    }
  });
}
