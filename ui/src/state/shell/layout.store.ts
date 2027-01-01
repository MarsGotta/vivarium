import { Injectable, type Signal, computed, inject, signal } from '@angular/core';
import type { LayoutSettings } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { type Column, DRAWN, type Room, type Widths, fitted } from '../../rules/shell/columns';

/** The widths of the workspace's side columns: the author's own, read from the space and kept there when they change. */
@Injectable({ providedIn: 'root' })
export class LayoutStore {
  private readonly engine = inject(Engine);
  private readonly chosen = signal<LayoutSettings>({ ...DRAWN, conversations: true });
  private queue = Promise.resolve();
  /** The row the columns stand in, which the workspace measures. */
  readonly room = signal<Room>({ row: Number.POSITIVE_INFINITY, navigator: true, panel: true });
  /** The widths as they show: the author's own, less what a narrower window takes from them. */
  readonly widths: Signal<Widths> = computed(() => fitted(this.chosen(), this.room()));
  /** Whether the list of conversations stands beside the chat, in the whole window and in a panel wide enough. */
  readonly conversations = computed(() => this.chosen().conversations);

  async load(): Promise<void> {
    const saved = await this.engine.layoutSettings().catch(() => null);
    if (saved) this.chosen.set(saved);
  }

  /** Whether the column shows another width than the drawn one: the author's own, or what a narrow window leaves it. */
  custom(column: Column): boolean {
    return this.widths()[column] !== DRAWN[column];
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

  /** Folds or unfolds the list of conversations, and keeps it so. */
  showConversations(shown: boolean): void {
    this.chosen.update((now) => ({ ...now, conversations: shown }));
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
