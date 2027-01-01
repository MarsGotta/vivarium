// Plain TypeScript, no framework: the outside changes that arrived while the editor was busy changing branches.

/** A branch file that changed outside Vivarium. */
export interface HeldChange {
  readonly workId: string;
  readonly branchId: string;
  readonly modifiedAt: number;
}

/**
 * Holds what the watcher reported while the editor was busy (a branch being opened, a save, a restore), so it is looked at once
 * the editor is free. It keeps the latest change of each branch, and it keeps those of branches that are not the one in the
 * editor yet: a branch the engine has read but the editor does not show yet is about to be, and a change between the two
 * would be missed otherwise. Whoever replays them checks them against what is open then.
 */
export class OutsideQueue<T extends HeldChange = HeldChange> {
  private readonly held = new Map<string, T>();

  hold(change: T): void {
    this.held.set(JSON.stringify([change.workId, change.branchId]), change);
  }

  /** Everything held, oldest branch first; the queue is empty afterwards. */
  take(): T[] {
    const changes = [...this.held.values()];
    this.held.clear();
    return changes;
  }
}
