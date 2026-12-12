import { Injectable, computed, inject, signal } from '@angular/core';
import type { PreferenceEdit, PreferencesView, StyleCapsView } from '../engine/bindings';
import { EngineError } from '../engine/client';
import { Engine } from '../engine/engine.service';

/** Which of the author's two pages about their rules is open. */
export type RulesPage = 'preferences' | 'caps';

/**
 * The author's preference rules and their caps: two pages of the author space, opened from the library's «Lo tuyo».
 * Everything is read from and written to Markdown files of the space through the engine.
 */
@Injectable({ providedIn: 'root' })
export class RulesStore {
  private readonly engine = inject(Engine);
  readonly page = signal<RulesPage | null>(null);
  readonly open = computed(() => this.page() !== null);
  readonly preferences = signal<PreferencesView | null>(null);
  readonly caps = signal<StyleCapsView | null>(null);
  readonly busy = signal(false);
  readonly failed = signal(false);
  /** The engine's words when it refused a line of the caps. */
  readonly refusal = signal<string | null>(null);

  async show(page: RulesPage): Promise<void> {
    this.page.set(page);
    await (page === 'preferences' ? this.loadPreferences() : this.loadCaps());
  }

  hide(): void {
    this.page.set(null);
  }

  /** Reads the rules without opening their page, for the library's row. */
  async refresh(): Promise<void> {
    await this.loadPreferences();
  }

  async add(edit: PreferenceEdit): Promise<boolean> {
    return this.change(async () => this.preferences.set(await this.engine.addPreference(edit)));
  }

  async edit(id: string, edit: PreferenceEdit): Promise<boolean> {
    return this.change(async () => this.preferences.set(await this.engine.editPreference(id, edit)));
  }

  async remove(id: string): Promise<boolean> {
    return this.change(async () => this.preferences.set(await this.engine.removePreference(id)));
  }

  async decide(id: string, accept: boolean, scene: string | null): Promise<boolean> {
    return this.change(async () => this.preferences.set(await this.engine.decidePreference(id, accept, scene)));
  }

  /** Saves the lines of one scope of the caps: a work's, or the shared ones when `workId` is null. */
  async saveCaps(workId: string | null, text: string): Promise<boolean> {
    this.refusal.set(null);
    return this.change(async () => this.caps.set(await this.engine.editStyleCaps(workId, text)));
  }

  private async change(job: () => Promise<void>): Promise<boolean> {
    if (this.busy()) return false;
    this.busy.set(true);
    try {
      await job();
      this.failed.set(false);
      return true;
    } catch (error) {
      if (error instanceof EngineError && error.code === 'invalid') this.refusal.set(error.detail);
      else this.failed.set(true);
      return false;
    } finally {
      this.busy.set(false);
    }
  }

  private async loadPreferences(): Promise<void> {
    try {
      this.preferences.set(await this.engine.preferences());
      this.failed.set(false);
    } catch {
      this.failed.set(true);
    }
  }

  private async loadCaps(): Promise<void> {
    try {
      this.caps.set(await this.engine.styleCaps());
      this.failed.set(false);
    } catch {
      this.failed.set(true);
    }
  }
}
