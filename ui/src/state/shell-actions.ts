import { Injectable, signal } from '@angular/core';

/**
 * Every action of the open work that has a button, a shortcut or a menu entry. The macOS menu bar and the
 * context menus run these by name; the screen that owns an action registers what it does and when it can,
 * so a menu never holds product logic of its own.
 */
export type ShellAction =
  | 'newBranch'
  | 'newRoot'
  | 'addMaterial'
  | 'review'
  | 'draft'
  | 'publish'
  | 'state'
  | 'outputs'
  | 'close'
  | 'treeSettings'
  | 'publishWork'
  | 'focus'
  | 'scene'
  | 'listen'
  | 'reveal'
  | 'navigator'
  | 'panel'
  | 'map'
  | 'chat'
  | 'metrics'
  | 'search';

interface Entry {
  readonly run: () => void;
  readonly enabled: () => boolean;
}

@Injectable({ providedIn: 'root' })
export class ShellActions {
  /** Every screen that owns an action, the latest last: the one on top is the one that answers. */
  private readonly entries = new Map<ShellAction, Entry[]>();
  /** Changes each time a screen takes an action or gives it back, so what asks `can` follows the registry. */
  private readonly registered = signal(0);

  /** Says what an action does and when it can be done; returns how to take it back when its screen goes. */
  register(action: ShellAction, run: () => void, enabled: () => boolean = () => true): () => void {
    const entry: Entry = { run, enabled };
    this.entries.set(action, [...(this.entries.get(action) ?? []), entry]);
    this.registered.update((count) => count + 1);
    return () => {
      const rest = (this.entries.get(action) ?? []).filter((other) => other !== entry);
      if (rest.length > 0) this.entries.set(action, rest);
      else this.entries.delete(action);
      this.registered.update((count) => count + 1);
    };
  }

  private top(action: ShellAction): Entry | undefined {
    this.registered();
    return this.entries.get(action)?.at(-1);
  }

  /** Whether the action exists and can be done now. */
  can(action: ShellAction): boolean {
    return this.top(action)?.enabled() ?? false;
  }

  /** Whether the action has a screen that owns it now, whether or not it can be done. */
  has(action: ShellAction): boolean {
    return this.top(action) !== undefined;
  }

  /** Runs the action when it can be done. */
  run(action: ShellAction): boolean {
    const entry = this.top(action);
    if (!entry?.enabled()) return false;
    entry.run();
    return true;
  }
}
