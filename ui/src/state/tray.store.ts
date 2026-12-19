import { Injectable, computed, inject, signal } from '@angular/core';
import type { TrayDecision, TrayItem, TrayOffer } from '../engine/bindings';
import { Engine } from '../engine/engine.service';

/** The review tray «Por revisar»: what the team proposed, the author's decision on each and the calm offer. */
@Injectable({ providedIn: 'root' })
export class TrayStore {
  private readonly engine = inject(Engine);
  private readonly work = signal<string | null>(null);
  readonly items = signal<readonly TrayItem[]>([]);
  readonly loaded = signal(false);
  readonly failed = signal(false);
  /** What went wrong with the author's last decision. */
  readonly issue = signal(false);
  readonly busy = signal(false);
  /** The proposal being edited before it is accepted, and her words so far. */
  readonly editing = signal<{ id: string; text: string } | null>(null);
  /** The offer the engine made at a natural close, until she opens it or leaves it for later. */
  readonly offer = signal<TrayOffer | null>(null);
  /** «Preparar el equipo»: idle, the conversation that prepares it is answering, it has answered, or its turn ended without an answer (refused, stopped, failed). */
  readonly preparation = signal<'idle' | 'running' | 'done' | 'failed'>('idle');
  readonly count = computed(() => this.items().length);
  private read = 0;
  private readonly listening = [
    this.engine.onTrayChanged(() => void this.refresh()).catch(() => null),
    this.engine.onTrayOffered((offer) => this.offer.set(offer)).catch(() => null),
  ];

  /** Shows the tray of this work (or of the space alone), and reads it again. */
  use(work: string | null): void {
    if (this.work() === work && this.loaded()) return;
    this.work.set(work);
    void this.refresh();
  }

  async refresh(): Promise<void> {
    const request = ++this.read;
    try {
      const items = await this.engine.tray(this.work());
      if (request !== this.read) return;
      this.items.set(items);
      this.failed.set(false);
    } catch {
      if (request === this.read) this.failed.set(true);
    } finally {
      if (request === this.read) this.loaded.set(true);
    }
  }

  edit(id: string | null): void {
    const item = this.items().find((one) => one.id === id);
    this.editing.set(item ? { id: item.id, text: item.text } : null);
  }

  type(text: string): void {
    this.editing.update((now) => (now ? { ...now, text } : now));
  }

  async decide(id: string, decision: TrayDecision): Promise<void> {
    if (this.busy()) return;
    this.busy.set(true);
    this.issue.set(false);
    try {
      this.items.set(await this.engine.decideTray(this.work(), id, decision));
      this.editing.set(null);
    } catch {
      this.issue.set(true);
      void this.refresh();
    } finally {
      this.busy.set(false);
    }
  }

  dismissOffer(): void {
    this.offer.set(null);
  }
}
