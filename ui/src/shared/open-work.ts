import { InjectionToken, type Signal } from '@angular/core';

/** What the pieces that draw the author's words need of the open work: which it is, what its branches are, and to open one. */
export interface OpenWork {
  readonly work: Signal<{ readonly id: string; readonly nodes: readonly { readonly id: string; readonly container: boolean }[] } | null>;
  openBranch(id: string): unknown;
}

/** The app gives it, so that no piece of `shared` knows a store. */
export const OPEN_WORK = new InjectionToken<OpenWork>('vv.openWork');
