import { Injectable, computed, effect, inject, resource, signal } from '@angular/core';
import type { ClaudeStatus, CodexStatus } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';

@Injectable({ providedIn: 'root' })
export class ConnectionsStore {
  private readonly engine = inject(Engine);
  private readonly request = signal<number | undefined>(undefined);
  private readonly status = resource({
    params: () => this.request(),
    loader: () => this.engine.claudeStatus(),
  });
  private readonly auth = signal<'connecting' | 'disconnecting' | null>(null);
  private readonly codexRequest = signal(0);
  private readonly codex = resource({
    params: () => this.codexRequest() || undefined,
    loader: () => this.engine.codexConnection(false),
  });
  private readonly codexLogin = signal(false);
  readonly codexState = computed(() => this.codexLogin() ? 'connecting' : this.codexStatus()?.kind);
  private readonly codexStatus = computed<CodexStatus | undefined>(() =>
    this.codex.error() ? { kind: 'error' } : this.codex.value());
  readonly codexConnected = computed(() => this.codexStatus()?.kind === 'connected');
  readonly anyConnected = computed(() => this.connected() || this.codexConnected());
  readonly screen = signal<'welcome' | 'connections' | null>(null);
  private readonly withoutAi = signal(false);
  readonly firstUse = signal(false);
  readonly setupFailed = signal(false);
  readonly state = computed(() => this.auth() ?? this.connection()?.kind ?? 'checking');
  readonly connection = computed<ClaudeStatus | undefined>(() =>
    this.status.error() ? { kind: 'error' } : this.status.value());
  readonly connected = computed(() => this.connection()?.kind === 'connected');
  /** There is an AI to talk to, and she has not chosen to go without one. */
  readonly available = computed(() => this.anyConnected() && !this.withoutAi());
  /** Claude is not there. While it is still being looked for, as when the app opens, nothing says that it is missing. */
  readonly away = computed(() => !this.connected() && this.state() !== 'checking');

  constructor() {
    effect((onCleanup) => {
      if (this.screen() !== 'connections' || this.state() !== 'error') return;
      const retry = setTimeout(() => this.refresh(), 60_000);
      onCleanup(() => clearTimeout(retry));
    });
    effect((onCleanup) => {
      if (this.screen() !== 'connections' || this.codexState() !== 'error') return;
      const retry = setTimeout(() => this.refreshCodex(), 60_000);
      onCleanup(() => clearTimeout(retry));
    });
  }

  welcome(): void {
    this.firstUse.set(true);
    this.screen.set('welcome');
  }

  open(): void {
    this.screen.set('connections');
    this.refresh();
    this.refreshCodex();
  }

  reopenOnboarding(): void {
    this.firstUse.set(true);
    this.open();
  }

  close(withoutAi = false): void {
    this.withoutAi.set(withoutAi);
    this.firstUse.set(false);
    this.screen.set(null);
  }

  refresh(): void {
    this.setupFailed.set(false);
    if (!this.auth()) this.request.update((request) => (request ?? 0) + 1);
  }

  async authenticate(signIn: boolean): Promise<void> {
    if (this.auth()) return;
    this.auth.set(signIn ? 'connecting' : 'disconnecting');
    try {
      this.status.set(await this.engine.claudeAuth(signIn));
    } catch {
      this.status.set({ kind: 'error' });
    } finally {
      this.auth.set(null);
    }
  }

  refreshCodex(): void {
    if (!this.codexLogin()) this.codexRequest.update((request) => request + 1);
  }

  async connectCodex(): Promise<void> {
    if (this.codexLogin()) return;
    this.codexLogin.set(true);
    try {
      this.codex.set(await this.engine.codexConnection(true));
    } catch {
      this.codex.set({ kind: 'error' });
    } finally {
      this.codexLogin.set(false);
    }
  }

  async cancelCodex(): Promise<void> {
    await this.engine.cancelCodexLogin();
  }

  async cancel(): Promise<void> {
    await this.engine.cancelClaudeAuth();
  }

  async setup(): Promise<void> {
    this.setupFailed.set(false);
    try {
      await this.engine.claudeSetup();
    } catch {
      this.setupFailed.set(true);
    }
  }
}
