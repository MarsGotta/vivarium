import { Injectable, computed, inject, resource, signal } from '@angular/core';
import type { SkillMode } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';

/** What a change of a skill that did not go through was. */
export type SkillFailure = 'mode' | 'hide' | 'show';

/** The skills of the author space and the mode each one has in the chat. */
@Injectable({ providedIn: 'root' })
export class SkillsStore {
  private readonly engine = inject(Engine);
  // Read again with `reload`, which keeps the list on screen while it is read: a changed request would clear it.
  private readonly listing = resource({ loader: () => this.engine.skills() });
  private readonly refusal = signal<SkillFailure | null>(null);
  readonly skills = computed(() => this.listing.value() ?? []);
  readonly loaded = computed(() => this.listing.hasValue());
  readonly unavailable = computed(() => this.listing.error() !== undefined);
  /** What the last change that did not go through was: the mode of a skill, or hiding or showing one. */
  readonly failed = this.refusal.asReadonly();

  refresh(): void {
    this.listing.reload();
  }

  async choose(name: string, mode: SkillMode): Promise<void> {
    this.refusal.set(null);
    try {
      await this.engine.setSkillMode(name, mode);
    } catch {
      this.refusal.set('mode');
    }
    this.refresh();
  }

  async hide(name: string, hidden: boolean): Promise<void> {
    this.refusal.set(null);
    try {
      await this.engine.setSkillHidden(name, hidden);
    } catch {
      this.refusal.set(hidden ? 'hide' : 'show');
    }
    this.refresh();
  }
}
