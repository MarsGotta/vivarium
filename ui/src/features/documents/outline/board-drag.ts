import { Injectable, inject, signal } from '@angular/core';
import type { BranchMove } from '../../../engine/bindings';
import { Engine } from '../../../engine/engine.service';
import { moveMessage } from '../../../rules/outline-views';
import { WorkStore } from '../../../state/work.store';

/** Where a dragged part would land: beside a card, or at the end of a group or a station. */
export type Drop = { unit: string; side: 'before' | 'after' } | { into: string };

/** A move that breaks the story's chronology, waiting for the author to confirm or cancel it. */
export interface Asking {
  readonly unit: string;
  readonly action: BranchMove;
  readonly message: string;
}

/**
 * A move on the Tablero (P19: «al arrastrar una parte, Vivarium avisa si rompe la cronología»): what is dragged and where it
 * would land, then the engine's word on the chronology before anything moves. When the move keeps it, the part lands at
 * once through the tree's own move (the navigator's rules and saving); when it breaks it, Vivarium says how and waits for the
 * author to confirm or cancel. One per Tablero.
 */
@Injectable()
export class BoardDrag {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  readonly dragging = signal<string | null>(null);
  readonly drop = signal<Drop | null>(null);
  readonly asking = signal<Asking | null>(null);
  readonly failed = signal(false);

  end(): void {
    this.dragging.set(null);
    this.drop.set(null);
  }

  /** Where the dragged part goes when it is let go, if anywhere. */
  dropped(): void {
    const unit = this.dragging();
    const drop = this.drop();
    this.end();
    if (!unit || !drop) return;
    const action: BranchMove = 'into' in drop ? { kind: 'into', target: drop.into } : { kind: drop.side, target: drop.unit };
    void this.move(unit, action);
  }

  /** Asks whether the move breaks the chronology; moves at once when it does not. */
  async move(unit: string, action: BranchMove): Promise<void> {
    const work = this.work.work();
    if (!work) return;
    this.failed.set(false);
    try {
      const message = moveMessage(await this.engine.outlineMoveCheck(work.id, unit, action));
      if (message) this.asking.set({ unit, action, message });
      else await this.land(unit, action);
    } catch {
      this.failed.set(true);
    }
  }

  async confirm(): Promise<void> {
    const asking = this.asking();
    this.asking.set(null);
    if (asking) await this.land(asking.unit, asking.action);
  }

  cancel(): void {
    this.asking.set(null);
  }

  private async land(unit: string, action: BranchMove): Promise<void> {
    const node = this.work.work()?.nodes.find((row) => row.id === unit);
    if (!node) return;
    try {
      if (!(await this.work.moveBranch(node, action))) this.failed.set(true);
    } catch {
      this.failed.set(true);
    }
  }
}
