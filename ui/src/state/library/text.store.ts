import { computed, Injectable, inject, signal } from '@angular/core';
import type { Font, TextSettings, Width } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { applyText, windowZoom } from '../../rules/text';

/** Applies how the author's text looks to this window and follows any later change, in any window. */
@Injectable({ providedIn: 'root' })
export class TextStore {
  private readonly engine = inject(Engine);
  private readonly chosen = signal<TextSettings>({ font: 'literata', width: 'medium', size: 18 });
  private readonly refusal = signal(false);
  /** What the author last asked for, kept or still on its way. */
  private readonly wanted = signal<TextSettings>(this.chosen());
  private readonly saving = signal(0);
  private queue = Promise.resolve();
  /** The pixels of this screen to each point, which tell the window's own zoom apart from the screen's. */
  private screenScale = 1;
  readonly choice = this.chosen.asReadonly();
  readonly failed = this.refusal.asReadonly();
  /** The size as the author moves it, ahead of what the engine has kept. */
  readonly size = computed(() => (this.saving() ? this.wanted() : this.chosen()).size);

  /** Connects this window before reading the saved choice, so a change in flight takes precedence. */
  async load(): Promise<void> {
    await this.watchWindow();
    let changed = false;
    await this.engine.onTextChanged((text) => {
      changed = true;
      this.apply(text);
    }).catch(() => undefined);
    const text = await this.engine.textSettings().catch(() => null);
    if (!changed && text !== null) this.apply(text);
  }

  /**
   * The window's zoom changes with its size and with the author's. The page hears of it as a resize, before it paints that frame,
   * so the text is never drawn at her size twice over.
   */
  private async watchWindow(): Promise<void> {
    window.addEventListener('resize', () => this.draw());
    await this.engine.onScreenScale((scale) => {
      this.screenScale = scale;
      this.draw();
    }).catch(() => undefined);
    this.screenScale = await this.engine.screenScale().catch(() => 1);
  }

  private draw(): void {
    applyText(document.documentElement, this.chosen(), windowZoom(window.devicePixelRatio, this.screenScale));
  }

  chooseFont(font: Font): Promise<void> {
    return this.change({ font });
  }

  chooseWidth(width: Width): Promise<void> {
    return this.change({ width });
  }

  /** While she drags the size, the window keeps the zoom it has. */
  holdZoom(held: boolean): Promise<void> {
    return this.engine.holdWindowZoom(held);
  }

  chooseSize(size: number): Promise<void> {
    return this.change({ size });
  }

  /** Saves the choice through the engine, which announces it to every window. Choices made in a row are saved in order. */
  private change(patch: Partial<TextSettings>): Promise<void> {
    const next = { ...this.wanted(), ...patch };
    this.wanted.set(next);
    this.saving.update((count) => count + 1);
    this.queue = this.queue.then(() => this.save(next));
    return this.queue;
  }

  /** Each choice carries the ones before it: one that another has already followed (a step of a drag) needs no saving. */
  private async save(next: TextSettings): Promise<void> {
    try {
      if (next !== this.wanted()) return;
      this.refusal.set(false);
      this.apply(await this.engine.textSettings(next));
    } catch {
      this.refusal.set(true);
      if (next === this.wanted()) this.wanted.set(this.chosen());
    } finally {
      this.saving.update((count) => count - 1);
    }
  }

  private apply(text: TextSettings): void {
    if (!this.saving()) this.wanted.set(text);
    this.chosen.set(text);
    this.draw();
  }
}
