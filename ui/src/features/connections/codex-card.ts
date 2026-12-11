import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiCard, KiIcon, KiProgress, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import { ConnectionsStore } from '../../state/connections.store';

@Component({
  selector: 'vv-codex-card',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiCard, KiIcon, KiProgress, KiStatus],
  templateUrl: './codex-card.html',
  styleUrl: './connection-card.css',
})
export class CodexCard {
  protected readonly store = inject(ConnectionsStore);
  protected readonly copy = es.codex;
  protected readonly connections = es.connections;
  protected readonly state = this.store.codexState;
  protected readonly detail = computed(() => {
    switch (this.state()) {
      case 'connecting':
        return { status: this.connections.connecting, body: this.copy.connectingBody, tone: 'info' } as const;
      case 'expired':
        return { status: this.copy.expired, body: this.copy.expiredBody, tone: 'warning' } as const;
      case 'error':
        return { status: this.connections.unavailable, body: this.connections.unavailableBody, tone: 'danger' } as const;
      default:
        return null;
    }
  });
}
