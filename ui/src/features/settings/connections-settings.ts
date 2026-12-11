import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiIcon, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import { ConnectionsStore } from '../../state/connections.store';
import { DictationStore } from '../../state/dictation.store';

type Tone = 'success' | 'neutral' | 'warning' | 'info';

/** One connection of the panel: how it stands, and what the author can do about it. */
interface Row {
  tone: Tone;
  status: string;
  action: { label: string; quiet: boolean; run: () => void } | null;
}

/**
 * The «Conexiones» panel of AjustesSecciones.dc.html: one row for each connection that works, Claude,
 * Codex and the local dictation model.
 */
@Component({
  selector: 'vv-connections-settings',
  changeDetection: ChangeDetectionStrategy.OnPush,
  imports: [KiButton, KiIcon, KiStatus, NgTemplateOutlet],
  templateUrl: './connections-settings.html',
  styleUrl: './panel.css',
})
export class ConnectionsSettings {
  private readonly store = inject(ConnectionsStore);
  private readonly dictation = inject(DictationStore);
  protected readonly copy = es.settings;
  protected readonly connections = es.connections;
  protected readonly codexCopy = es.codex;
  protected readonly dictationCopy = es.dictation;

  protected readonly claude = computed<Row>(() => {
    const text = this.connections;
    switch (this.store.state()) {
      case 'connected':
        return { tone: 'success', status: text.connected, action: this.quiet(text.disconnect, () => void this.store.authenticate(false)) };
      case 'signedOut':
        return { tone: 'neutral', status: text.signedOut, action: this.action(text.connect, () => void this.store.authenticate(true)) };
      case 'missing':
        return { tone: 'warning', status: text.missing, action: this.action(text.install, () => void this.store.setup()) };
      case 'outdated':
        return { tone: 'warning', status: text.outdated, action: this.action(text.update, () => void this.store.setup()) };
      case 'error':
        return { tone: 'warning', status: text.unavailable, action: this.action(text.retry, () => this.store.refresh()) };
      case 'connecting':
        return { tone: 'info', status: text.connecting, action: null };
      case 'disconnecting':
        return { tone: 'info', status: text.disconnecting, action: null };
      default:
        return { tone: 'info', status: text.checking, action: null };
    }
  });

  /** Codex shows only once it is installed. */
  protected readonly codex = computed<Row | null>(() => {
    const text = this.connections;
    switch (this.store.codexState()) {
      case undefined:
      case 'missing':
        return null;
      case 'connected':
        return { tone: 'success', status: text.connected, action: null };
      case 'expired':
        return { tone: 'warning', status: this.codexCopy.expired, action: this.action(this.codexCopy.reconnect, () => void this.store.connectCodex()) };
      case 'signedOut':
        return { tone: 'neutral', status: text.signedOut, action: this.action(text.connect, () => void this.store.connectCodex()) };
      case 'connecting':
        return { tone: 'info', status: text.connecting, action: this.quiet(text.cancel, () => void this.store.cancelCodex()) };
      default:
        return { tone: 'warning', status: text.unavailable, action: this.action(text.retry, () => this.store.refreshCodex()) };
    }
  });

  /** Dictation shows once its model is known. */
  protected readonly dictationRow = computed<Row | null>(() => {
    const model = this.dictation.model();
    if (!model) return null;
    return model.kind === 'ready'
      ? { tone: 'success', status: this.dictationCopy.ready, action: null }
      : { tone: 'neutral', status: this.copy.dictationOff, action: null };
  });

  constructor() {
    this.store.refresh();
    this.store.refreshCodex();
  }

  private action(label: string, run: () => void): Row['action'] {
    return { label, quiet: false, run };
  }

  private quiet(label: string, run: () => void): Row['action'] {
    return { label, quiet: true, run };
  }
}
