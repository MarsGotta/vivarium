import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { KiAlert, KiButton, KiIcon } from '@kimen/angular';
import { ClaudeCard } from './claude-card';
import { CodexCard } from './codex-card';
import { DictationCard } from './dictation-card';
import { es } from '../../../copy/es';
import { Copa } from '../../../shared/copa';
import { Wordmark } from './wordmark';
import { ConnectionsStore } from '../../../state/team/connections.store';

@Component({
  selector: 'vv-connections',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [Copa, Wordmark, KiAlert, KiButton, KiIcon, ClaudeCard, CodexCard, DictationCard],
  templateUrl: './connections.html',
  styleUrl: './connections.css',
  host: { '(window:focus)': 'whenBack()' },
})
export class Connections {
  protected readonly store = inject(ConnectionsStore);
  protected readonly welcome = es.welcome;
  protected readonly copy = es.connections;
  protected whenBack(): void {
    const state = this.store.state();
    if (this.store.screen() === 'connections' && (state === 'missing' || state === 'outdated')) this.store.refresh();
  }
}
