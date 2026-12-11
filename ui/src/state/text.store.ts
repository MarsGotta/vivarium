import { Injectable, inject, signal } from '@angular/core';
import type { Font, TextSettings, Width } from '../engine/bindings';
import { Engine } from '../engine/engine.service';
import { applyText } from '../rules/text';

/** Applies how the author's text looks to this window and follows any later change, in any window. */
@Injectable({ providedIn: 'root' })
export class TextStore {
  private readonly engine = inject(Engine);
  private readonly chosen = signal<TextSettings>({ font: 'literata', width: 'medium', size: 18 });
  private readonly refusal = signal(false);
  private latest: TextSettings = this.chosen();
  private queue = Promise.resolve();
  private saving = 0;
  readonly choice = this.chosen.asReadonly();
  readonly failed = this.refusal.asReadonly();

  /** Connects this window before reading the saved choice, so a change in flight takes precedence. */
  async load(): Promise<void> {
    let changed = false;
    await this.engine.onTextChanged((text) => {
      changed = true;
      this.apply(text);
    }).catch(() => undefined);
    const text = await this.engine.textSettings().catch(() => null);
    if (!changed && text !== null) this.apply(text);
  }

  chooseFont(font: Font): Promise<void> {
    return this.change({ font });
  }

  chooseWidth(width: Width): Promise<void> {
    return this.change({ width });
  }

  chooseSize(size: number): Promise<void> {
    return this.change({ size });
  }

  /** Saves the choice through the engine, which announces it to every window. Choices made in a row are saved in order. */
  private change(patch: Partial<TextSettings>): Promise<void> {
    this.latest = { ...this.latest, ...patch };
    const next = this.latest;
    this.saving += 1;
    this.queue = this.queue.then(() => this.save(next));
    return this.queue;
  }

  private async save(next: TextSettings): Promise<void> {
    this.refusal.set(false);
    try {
      await this.engine.textSettings(next);
    } catch {
      this.refusal.set(true);
    } finally {
      this.saving -= 1;
    }
  }

  private apply(text: TextSettings): void {
    if (this.saving === 0) this.latest = text;
    this.chosen.set(text);
    applyText(document.documentElement, text);
  }
}
