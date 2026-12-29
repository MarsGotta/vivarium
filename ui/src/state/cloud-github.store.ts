import { Injectable, computed, inject, signal } from '@angular/core';
import type { GithubSignIn } from '../engine/bindings';
import { Engine } from '../engine/engine.service';

/** The sign-in of GitHub, as the engine tells it. It is offered whenever the engine does not say it cannot be used. */
@Injectable({ providedIn: 'root' })
export class CloudGithubStore {
  private readonly engine = inject(Engine);
  readonly signIn = signal<GithubSignIn>({ type: 'unavailable' });
  readonly available = computed(() => this.signIn().type !== 'unavailable');

  constructor() {
    void this.engine.onGithubSignIn((state) => this.signIn.set(state)).catch(() => undefined);
    void this.refresh();
  }

  async refresh(): Promise<void> {
    try {
      this.signIn.set(await this.engine.githubSignIn());
    } catch {
      this.signIn.set({ type: 'unavailable' });
    }
  }

  /** Asks for a code, unless she is in already, and opens the page where she types it. `again` asks to use another account. */
  async start(again = false): Promise<void> {
    if (!again && this.signIn().type === 'signedIn') return;
    try {
      const state = await this.engine.startGithubSignIn();
      this.signIn.set(state);
      if (state.type === 'waiting') await this.open('code');
    } catch {
      this.signIn.set({ type: 'failed' });
    }
  }

  async open(page: 'code' | 'access'): Promise<void> {
    await this.engine.openGithubPage(page).catch(() => undefined);
  }

  /** Stops waiting for her; being signed in stays. */
  async cancel(): Promise<void> {
    if (this.signIn().type !== 'waiting') return;
    this.signIn.set(await this.engine.cancelGithubSignIn());
  }
}
