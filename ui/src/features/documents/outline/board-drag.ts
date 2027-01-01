import { Injectable, inject, signal } from '@angular/core';
import type { BranchMove, OutlineUnit } from '../../../engine/bindings';
import { cardTitle } from '../../../rules/documents/outline-edit';
import { OutlineEditStore } from '../../../state/documents/outline-edit.store';

/** Where a dragged part would land: beside a card, or at the end of a group or a station. */
export type Drop = { unit: string; side: 'before' | 'after' } | { into: string };

/**
 * What is dragged on the Tablero and where it would land. The part lands at once through the tree's own move, with
 * «Deshacer»; when it broke the order of the days the question about its date follows. It also knows the part just added,
 * whose card opens. One per Tablero.
 */
@Injectable()
export class BoardDrag {
  private readonly edit = inject(OutlineEditStore);
  readonly dragging = signal<string | null>(null);
  readonly drop = signal<Drop | null>(null);
  readonly added = signal<string | null>(null);
  /** The name of what is dragged, as its card says it. */
  private card = '';

  take(unit: OutlineUnit): void {
    this.card = cardTitle(unit);
    this.dragging.set(unit.id);
  }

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
    void this.edit.move(unit, action, this.card, station);
  }
}
