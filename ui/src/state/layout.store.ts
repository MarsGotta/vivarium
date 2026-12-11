import { Injectable, inject, signal } from '@angular/core';
import { Engine } from '../engine/engine.service';
import { type Column, DRAWN, type Widths } from '../rules/columns';

/** The widths of the workspace's side columns: the author's own, read from the space and kept there when they change. */
@Injectable({ providedIn: 'root' })
export class LayoutStore {
  private readonly engine = inject(Engine);
  private readonly chosen = signal<Widths>(DRAWN);
  private queue = Promise.resolve();
  readonly widths = this.chosen.asReadonly();

  async load(): Promise<void> {
    const saved = await this.engine.layoutSettings().catch(() => null);
    if (saved) this.chosen.set({ navigator: saved.navigator, panel: saved.panel });
  }

  /** Whether the author set this column's width, so it is the width in every state of the panel. */
  custom(column: Column): boolean {
    return this.chosen()[column] !== DRAWN[column];
  }

  /** Shows `width` at once, without keeping it: a drag calls this as the pointer moves. */
  preview(column: Column, width: number): void {
    this.chosen.update((now) => ({ ...now, [column]: width }));
  }

  /** Shows `width` and keeps it in the space. */
  set(column: Column, width: number): void {
    this.preview(column, width);
    this.keep();
  }

  /** Brings the column back to the width the design draws. */
  restore(column: Column): void {
    this.set(column, DRAWN[column]);
  }

  /** Keeps the widths shown now. Saves go one after another, so the last one wins. */
  keep(): void {
    const next = this.chosen();
    this.queue = this.queue.then(() => this.engine.layoutSettings(next)).then(() => undefined, () => undefined);
  }
}
