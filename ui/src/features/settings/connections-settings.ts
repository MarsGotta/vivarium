import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { KiButton, KiIcon, KiStatus } from '@kimen/angular';
import { es } from '../../copy/es';
import { ConnectionsStore } from '../../state/team/connections.store';
import { Engine } from '../../engine/engine.service';
import { progressOf, sizeOf, totalOf } from '../../rules/language/dictation';
import { DictationStore } from '../../state/language/dictation.store';
import { DevicesSettings } from './devices-settings';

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
  imports: [DevicesSettings, KiButton, KiIcon, KiStatus, NgTemplateOutlet],
  templateUrl: './connections-settings.html',
  styleUrl: './panel.css',
})
export class ConnectionsSettings {
  private readonly store = inject(ConnectionsStore);
  private readonly dictation = inject(DictationStore);
  private readonly engine = inject(Engine);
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
        // Not installed is a calm state, the same for Claude as for Codex: the warning colour is Salud's alone.
        return { tone: 'neutral', status: text.missing, action: this.action(text.installShort, () => void this.store.setup()) };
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

  /** Codex, always: «No instalado» with its way to install when the command is not there. */
  protected readonly codex = computed<Row>(() => {
    const text = this.connections;
    switch (this.store.codexState()) {
      case 'missing':
        return { tone: 'neutral', status: text.missing, action: this.action(text.installShort, () => void this.install()) };
      case 'connected':
        return { tone: 'success', status: text.connected, action: null };
      case 'expired':
        return { tone: 'warning', status: this.codexCopy.expired, action: this.action(this.codexCopy.reconnect, () => void this.store.connectCodex()) };
      case 'signedOut':
        return { tone: 'neutral', status: text.signedOut, action: this.action(text.connect, () => void this.store.connectCodex()) };
      case 'connecting':
        return { tone: 'info', status: text.connecting, action: this.quiet(text.cancel, () => void this.store.cancelCodex()) };
      case undefined:
        return { tone: 'info', status: text.checking, action: null };
      default:
        return { tone: 'warning', status: text.unavailable, action: this.action(text.retry, () => this.store.refreshCodex()) };
    }
  });

  /** Dictation, always: its model's size before anything is downloaded, and how the download stands. */
  protected readonly dictationRow = computed<Row & { size: string | null }>(() => {
    const model = this.dictation.model();
    const text = this.dictationCopy;
    if (!model) return { tone: 'info', status: this.connections.checking, action: null, size: null };
    const size = sizeOf(totalOf(model));
    switch (model.kind) {
      case 'ready':
        return { tone: 'success', status: text.ready, action: null, size };
      case 'downloading':
        return { tone: 'info', status: progressOf(model.received, model.total), action: this.quiet(text.pause, () => this.dictation.pause()), size };
      case 'partial':
        return { tone: 'warning', status: text.interruptedShort, action: this.action(text.resume, () => this.dictation.download()), size };
      default:
        return { tone: 'neutral', status: this.copy.dictationOff, action: this.action(text.download, () => this.dictation.download()), size };
    }
  });

  constructor() {
    this.store.refresh();
    this.store.refreshCodex();
  }

  /** Opens OpenAI's instructions for the Codex command, as the welcome's card does. */
  private async install(): Promise<void> {
    try {
      await this.engine.codexSetup();
    } catch {
      // The card of the welcome says when the setup cannot start; here the row stays as it was.
    }
  }

  /** Shows the Connections screen in the main window, with all three services and their notes. */
  protected openScreen(): void {
    void this.engine.openConnectionsScreen();
  }

  private action(label: string, run: () => void): Row['action'] {
    return { label, quiet: false, run };
  }

  private quiet(label: string, run: () => void): Row['action'] {
    return { label, quiet: true, run };
  }
}
