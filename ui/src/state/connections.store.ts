import { Injectable, computed, effect, inject, resource, signal } from '@angular/core';
import type { ClaudeStatus } from '../engine/bindings';
import { Engine } from '../engine/engine.service';

@Injectable({ providedIn: 'root' })
export class ConnectionsStore {
  private readonly engine = inject(Engine);
  private readonly request = signal<number | undefined>(undefined);
  private readonly status = resource({
    params: () => this.request(),
    loader: () => this.engine.claudeStatus(),
  });
  private readonly auth = signal<'connecting' | 'disconnecting' | null>(null);
  readonly screen = signal<'welcome' | 'connections' | null>(null);
  readonly firstUse = signal(false);
  readonly setupFailed = signal(false);
  readonly state = computed(() => this.auth() ?? this.connection()?.kind ?? 'checking');
  readonly connection = computed<ClaudeStatus | undefined>(() =>
    this.status.error() ? { kind: 'error' } : this.status.value());
  readonly connected = computed(() => this.connection()?.kind === 'connected');

  constructor() {
    effect((onCleanup) => {
      if (this.screen() !== 'connections' || this.state() !== 'error') return;
      const retry = setTimeout(() => this.refresh(), 60_000);
      onCleanup(() => clearTimeout(retry));
    });
  }

  welcome(): void {
    if (localStorage.getItem('vivarium-welcome') === 'seen') return;
    this.firstUse.set(true);
    this.screen.set('welcome');
  }

  open(): void {
    this.screen.set('connections');
    this.refresh();
  }

  close(): void {
    if (this.firstUse()) localStorage.setItem('vivarium-welcome', 'seen');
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
