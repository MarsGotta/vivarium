import { Injectable, inject } from '@angular/core';
import { EngineError } from '../engine/client';
import { Engine } from '../engine/engine.service';
import { WorkStore } from './work.store';

/** What came of a block dropped on another part or document. */
export type BlockMoveResult = 'moved' | 'locked' | 'stale' | 'failed';

/** The two files of the move made last, and what the notice calls the one that received. */
export interface BlockMove {
  workId: string;
  from: string;
  to: string;
  name: string;
  count: number;
}

/**
 * Blocks the author dragged from the part in the editor to another part or document. The engine writes both
 * files in one step or none; the part in the editor then opens again from what was saved.
 */
@Injectable({ providedIn: 'root' })
export class BlockMoveStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private last: BlockMove | null = null;

  /** The move made last, while it can be taken back. */
  made(): BlockMove | null {
    return this.last;
  }

  /** Moves the blocks to the end of `to`. The editor is settled first, so that what moves is what was saved. */
  async move(to: string, blockIds: readonly string[]): Promise<BlockMoveResult> {
    const from = this.ready(to, blockIds);
    const work = this.work.work();
    if (!from || !work) return 'failed';
    try {
      const done = await this.work.changeSavedPart(from, () => this.write(work.id, { from, to, blockIds: [...blockIds] }));
      if (!done) return 'stale';
      this.last = { workId: work.id, from, to, name: this.nameOf(to), count: blockIds.length };
      return 'moved';
    } catch (error) {
      return error instanceof EngineError && error.code === 'locked' ? 'locked' : 'failed';
    }
  }

  /** The part in the editor, when blocks may leave it for `to` now. */
  private ready(to: string, blockIds: readonly string[]): string | null {
    const from = this.work.loaded()?.view.id;
    return from && from !== to && blockIds.length > 0 && !this.work.editorBusy() ? from : null;
  }

  private nameOf(id: string): string {
    return this.work.work()?.nodes.find((node) => node.id === id)?.label ?? id;
  }

  /** Asks the engine for the move, over the revision the editor holds once it is settled. */
  private async write(workId: string, move: { from: string; to: string; blockIds: string[] }): Promise<void> {
    const base = this.work.loaded()?.revision;
    if (base === undefined) throw new EngineError('invalid', null);
    await this.engine.moveBlocks(workId, { ...move, base });
  }

  /** Takes back the move made last: both files go back to what they were, or nothing changes. */
  async undo(): Promise<boolean> {
    const move = this.last;
    if (!move) return false;
    this.last = null;
    try {
      const done = await this.work.changeSavedPart(move.from, () => this.engine.undoBlockMove(move.workId, move.from, move.to));
      return done;
    } catch {
      return false;
    }
  }
}
