import { Injectable, computed, inject, signal } from '@angular/core';
import type { HubView } from '../engine/bindings';
import { Engine } from '../engine/engine.service';

/**
 * The Mac as the hub of the author's iPhone and iPad: the devices paired, and the pairing window with its QR code. The engine
 * decides everything; this store only asks and shows what it answers.
 */
@Injectable({ providedIn: 'root' })
export class HubStore {
  private readonly engine = inject(Engine);
  private readonly current = signal<HubView | null>(null);
  readonly failed = signal(false);
  readonly view = this.current.asReadonly();
  readonly devices = computed(() => this.current()?.devices ?? []);
  readonly offer = computed(() => this.current()?.offer ?? null);
  readonly confirm = computed(() => this.current()?.confirm ?? null);
  private expiry: ReturnType<typeof setTimeout> | undefined;
  private listening = false;

  /** Reads the hub, and keeps reading it when the engine says it changed. */
  start(): void {
    void this.refresh();
    if (this.listening) return;
    this.listening = true;
    void this.engine.onHubChanged(() => void this.refresh());
  }

  async refresh(): Promise<void> {
    await this.take(() => this.engine.hubView());
  }

  async open(): Promise<void> {
    this.failed.set(false);
    await this.take(() => this.engine.hubOpenPairing());
  }

  async close(): Promise<void> {
    await this.take(() => this.engine.hubClosePairing());
  }

  async confirmPairing(): Promise<void> {
    await this.take(() => this.engine.hubConfirmPairing());
  }

  async remove(fingerprint: string): Promise<void> {
    await this.take(() => this.engine.hubRemoveDevice(fingerprint));
  }

  private async take(ask: () => Promise<HubView>): Promise<void> {
    try {
      this.current.set(await ask());
    } catch {
      this.failed.set(true);
      return;
    }
    // A window that runs out is closed by the clock, which no event announces: read again when it does. A question left
    // unanswered ends after two minutes the same way.
    clearTimeout(this.expiry);
    const offer = this.current()?.offer;
    if (offer) this.expiry = setTimeout(() => void this.refresh(), Math.max(offer.expiresAt * 1000 - Date.now(), 0) + 500);
  }
}
