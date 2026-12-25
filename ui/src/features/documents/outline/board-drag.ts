import { Injectable, inject, signal } from '@angular/core';
import type { BranchMove } from '../../../engine/bindings';
import { OutlineEditStore } from '../../../state/outline-edit.store';

/** Where a dragged part would land: beside a card, or at the end of a group or a station. */
export type Drop = { unit: string; side: 'before' | 'after' } | { into: string };

/**
 * What is dragged on the Tablero and where it would land. The part lands at once through the tree's own move, with
 * «Deshacer»; when it broke the order of the days the question about its date follows. One per Tablero.
 */
@Injectable()
export class BoardDrag {
  private readonly edit = inject(OutlineEditStore);
  readonly dragging = signal<string | null>(null);
  readonly drop = signal<Drop | null>(null);

  end(): void {
    this.dragging.set(null);
    this.drop.set(null);
  }

  /** Where the dragged part goes when it is let go, if anywhere; `station` names the one it goes to, when it changes. */
  dropped(station: string | null): void {
    const unit = this.dragging();
    const drop = this.drop();
    this.end();
    if (!unit || !drop) return;
    const action: BranchMove = 'into' in drop ? { kind: 'into', target: drop.into } : { kind: drop.side, target: drop.unit };
    void this.edit.move(unit, action, station);
  }
}
