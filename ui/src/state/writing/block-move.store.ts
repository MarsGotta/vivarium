import { Injectable, inject } from '@angular/core';
import { es, fill } from '../../copy/es';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { type NoticeAction, Notices } from '../base/notices.store';
import { EngineWritesStore } from './engine-writes.store';
import { EditorSessionStore } from './editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** What came of a block dropped on another part or document. */
type BlockMoveResult = 'moved' | 'locked' | 'stale' | 'failed';

/** The two files of the move made last. */
interface BlockMove {
  workId: string;
  from: string;
  to: string;
}

/**
 * Blocks the author dragged from the part in the editor to another part or document. The engine writes both
 * files in one step or none; the part in the editor then opens again from what was saved. The author is told
 * what came of it, with the way to take it back.
 */
@Injectable({ providedIn: 'root' })
export class BlockMoveStore {
  private readonly engine = inject(Engine);
  private readonly writes = inject(EngineWritesStore);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly notices = inject(Notices);
  private last: BlockMove | null = null;

  /** Moves the blocks to the end of `to` and says what came of it. */
  async move(to: string, blockIds: readonly string[]): Promise<void> {
    const copy = es.blocks;
    const result = await this.tried(to, blockIds);
    const name = this.openWork.work()?.nodes.find((node) => node.id === to)?.label ?? to;
    if (result === 'moved') {
      this.done(fill(blockIds.length > 1 ? copy.movedMany : copy.movedOne, { name }), { label: copy.undo, run: () => void this.undo() });
      return;
    }
    this.failed(result === 'locked' ? fill(copy.moveLocked, { name }) : result === 'stale' ? copy.moveStale : copy.moveFailed);
  }

  /** The editor is settled first, so that what moves is what was saved. */
  private async tried(to: string, blockIds: readonly string[]): Promise<BlockMoveResult> {
    const from = this.ready(to, blockIds);
    const work = this.openWork.work();
    if (!from || !work) return 'failed';
    try {
      const done = await this.writes.changeSavedPart(from, () => this.write(work.id, { from, to, blockIds: [...blockIds] }));
      if (!done) return 'stale';
      this.last = { workId: work.id, from, to };
      return 'moved';
    } catch (error) {
      return error instanceof EngineError && error.code === 'locked' ? 'locked' : 'failed';
    }
  }

  /** The part in the editor, when blocks may leave it for `to` now. */
  private ready(to: string, blockIds: readonly string[]): string | null {
    const from = this.session.loaded()?.view.id;
    return from && from !== to && blockIds.length > 0 && !this.session.editorBusy() ? from : null;
  }

  /** Asks the engine for the move, over the revision the editor holds once it is settled. */
  private async write(workId: string, move: { from: string; to: string; blockIds: string[] }): Promise<void> {
    const base = this.session.loaded()?.revision;
    if (base === undefined) throw new EngineError('invalid', null);
    await this.engine.moveBlocks(workId, { ...move, base });
  }

  /** «Deshacer» on the notice: the blocks go back to their part, and both files are as they were. */
  private async undo(): Promise<void> {
    if (await this.undone()) this.done(es.blocks.moveUndone);
    else this.failed(es.blocks.moveFailed);
  }

  /** Takes back the move made last: both files go back to what they were, or nothing changes. */
  private async undone(): Promise<boolean> {
    const move = this.last;
    if (!move) return false;
    this.last = null;
    try {
      return await this.writes.changeSavedPart(move.from, () => this.engine.undoBlockMove(move.workId, move.from, move.to));
    } catch {
      return false;
    }
  }

  /** What was done carries a check, as the boards draw it; what could not be done carries no icon. */
  private done(text: string, action: NoticeAction | null = null): void {
    this.notices.say({ text, icon: 'check', action });
  }

  private failed(text: string): void {
    this.notices.say({ text });
  }
}
