import { Injectable, signal } from '@angular/core';
import type { BranchNode } from '../../engine/bindings';

/** The question a branch action asks before it does anything. */
export type BranchDialogKind =
  | { readonly kind: 'rename'; readonly node: BranchNode }
  | { readonly kind: 'archive'; readonly node: BranchNode }
  | { readonly kind: 'delete'; readonly node: BranchNode }
  | { readonly kind: 'type'; readonly node: BranchNode }
  | { readonly kind: 'named' };

/** Which branch dialog is open. */
@Injectable({ providedIn: 'root' })
export class BranchDialogs {
  readonly open = signal<BranchDialogKind | null>(null);

  show(dialog: BranchDialogKind): void {
    this.open.set(dialog);
  }

  close(): void {
    this.open.set(null);
  }
}
