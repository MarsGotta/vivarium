import { Injectable, inject, signal } from '@angular/core';
import type { Appearance } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { windowAppearance } from '../../rules/library/appearance';

/** Applies the space's appearance to this window and follows any later changes. */
@Injectable({ providedIn: 'root' })
export class AppearanceStore {
  private readonly engine = inject(Engine);
  private readonly control = windowAppearance();
  private readonly chosen = signal<Appearance>('system');
  private readonly refusal = signal(false);
  private saving = false;
  readonly choice = this.chosen.asReadonly();
  readonly failed = this.refusal.asReadonly();

  /** Connects this window before reading the initial choice, so a change in flight takes precedence. */
  async load(): Promise<void> {
    let changed = false;
    await this.engine.onAppearanceChanged((appearance) => {
      changed = true;
      this.apply(appearance);
    }).catch(() => undefined);
    const appearance = await this.engine.appearance().catch(() => null);
    if (!changed && appearance !== null) this.apply(appearance);
  }

  /** Saves the choice through the engine, which announces it to every window. */
  async choose(next: Appearance): Promise<void> {
    if (this.saving || next === this.chosen()) return;
    this.saving = true;
    this.refusal.set(false);
    try {
      await this.engine.appearance(next);
    } catch {
      this.refusal.set(true);
    } finally {
      this.saving = false;
    }
  }

  private apply(appearance: Appearance): void {
    this.chosen.set(appearance);
    this.control.choose(appearance);
  }
}
