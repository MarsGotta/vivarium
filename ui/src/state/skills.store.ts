import { Injectable, computed, inject, resource, signal } from '@angular/core';
import type { SkillMode } from '../engine/bindings';
import { Engine } from '../engine/engine.service';

/** The skills of the author space and the mode each one has in the chat. */
@Injectable({ providedIn: 'root' })
export class SkillsStore {
  private readonly engine = inject(Engine);
  private readonly request = signal(0);
  private readonly listing = resource({
    params: () => this.request(),
    loader: () => this.engine.skills(),
  });
  private readonly refusal = signal(false);
  readonly skills = computed(() => this.listing.value() ?? []);
  readonly loaded = computed(() => this.listing.hasValue());
  readonly unavailable = computed(() => this.listing.error() !== undefined);
  readonly failed = this.refusal.asReadonly();

  refresh(): void {
    this.request.update((request) => request + 1);
  }

  async choose(name: string, mode: SkillMode): Promise<void> {
    this.refusal.set(false);
    try {
      await this.engine.setSkillMode(name, mode);
    } catch {
      this.refusal.set(true);
    }
    this.refresh();
  }

  async hide(name: string, hidden: boolean): Promise<void> {
    this.refusal.set(false);
    try {
      await this.engine.setSkillHidden(name, hidden);
    } catch {
      this.refusal.set(true);
    }
    this.refresh();
  }
}
