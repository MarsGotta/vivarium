import { DestroyRef, Injectable, inject, signal } from '@angular/core';
import type { BranchNode } from '../engine/bindings';

/** The question a branch action asks before it does anything. */
export type BranchDialogKind =
  | { readonly kind: 'rename'; readonly node: BranchNode }
  | { readonly kind: 'archive'; readonly node: BranchNode }
  | { readonly kind: 'delete'; readonly node: BranchNode }
  | { readonly kind: 'type'; readonly node: BranchNode }
  | { readonly kind: 'named' };

/** A passing notice with one action to take it back. */
export interface BranchNotice {
  readonly text: string;
  readonly action: string | null;
  readonly undo: (() => void) | null;
}

const NOTICE_MS = 6000;

/** Which branch dialog is open, and the notice that follows what the author did. */
@Injectable({ providedIn: 'root' })
export class BranchDialogs {
  readonly open = signal<BranchDialogKind | null>(null);
  readonly notice = signal<BranchNotice | null>(null);
  private timer: ReturnType<typeof setTimeout> | undefined;

  constructor() {
    inject(DestroyRef).onDestroy(() => clearTimeout(this.timer));
  }

  show(dialog: BranchDialogKind): void {
    this.open.set(dialog);
  }

  close(): void {
    this.open.set(null);
  }

  /** Shows a notice for a few seconds. */
  say(text: string, action: string | null = null, undo: (() => void) | null = null): void {
    clearTimeout(this.timer);
    this.notice.set({ text, action, undo });
    this.timer = setTimeout(() => this.notice.set(null), NOTICE_MS);
  }

  dismiss(): void {
    clearTimeout(this.timer);
    this.notice.set(null);
  }
}
