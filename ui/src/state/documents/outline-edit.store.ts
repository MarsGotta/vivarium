import { Injectable, inject, signal } from '@angular/core';
import { discoveries } from '../../copy/discoveries';
import { es, fill } from '../../copy/es';
import type { BranchMove, OutlineChange, OutlineMoveCheck, OutlineReceipt } from '../../engine/bindings';
import { Engine } from '../../engine/engine.service';
import { type DayQuestion, dayQuestion } from '../../rules/documents/outline-edit';
import { Notices } from '../base/notices.store';
import { EngineWritesStore } from '../writing/engine-writes.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** A move that broke the order of the days, landed, with its question still open. */
export interface AskingDay extends DayQuestion {
  readonly unit: string;
  readonly undo: string | null;
}

const copy = es.outlineViews;

/**
 * What the author changes in the Escaleta's views (P19): each change is one call to the engine, made with the outline's
 * editor settled and read again afterwards, so nothing it holds is written over it. A move lands at once and can be taken
 * back; when it broke the order of the days it asks, once, what to do with the unit's date.
 */
@Injectable({ providedIn: 'root' })
export class OutlineEditStore {
  private readonly engine = inject(Engine);
  private readonly writes = inject(EngineWritesStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly notices = inject(Notices);
  readonly asking = signal<AskingDay | null>(null);
  readonly failed = signal(false);
  /** The units this window just wrote, which are not marked as changed from outside. */
  private readonly own = new Set<string>();
  /** Writes go one after another: each one reads what the one before left. */
  private queue: Promise<unknown> = Promise.resolve();

  private outlineId(): string {
    return this.openWork.work()?.documents.find((document) => document.kind === 'outline')?.id ?? 'outline.md';
  }

  private settled<T>(write: (workId: string) => Promise<T>): Promise<{ value: T } | null> {
    const next = this.queue.then(() => this.write(write));
    this.queue = next;
    return next;
  }

  /** Runs `write` with the outline settled, then reads the tree again. Null when nothing was written. */
  private async write<T>(write: (workId: string) => Promise<T>): Promise<{ value: T } | null> {
    const work = this.openWork.work();
    if (!work) return null;
    this.failed.set(false);
    let made: { value: T } | null = null;
    try {
      const done = await this.writes.changeSavedPart(this.outlineId(), async () => {
        made = { value: await write(work.id) };
        await this.openWork.readAgain(work.id);
      });
      if (!done) this.failed.set(true);
    } catch {
      this.failed.set(true);
    }
    return made;
  }

  async change(change: OutlineChange): Promise<OutlineReceipt | null> {
    if ('branch' in change) this.own.add(change.branch);
    const made = await this.settled((workId) => this.engine.outlineChange(workId, change));
    if (made?.value.id) this.own.add(made.value.id);
    return made?.value ?? null;
  }

  /** Whether a unit's new words were written here; asked once. */
  wrote(unit: string): boolean {
    return this.own.delete(unit);
  }

  /** Pressed from the notice, maybe with the outline out of sight: a refusal is said there too. */
  async undo(token: string): Promise<void> {
    if (!(await this.settled((workId) => this.engine.outlineUndo(workId, token)))) this.notices.say({ text: discoveries.undoFailed });
  }

  /**
   * Moves a branch and says so with «Deshacer», naming it as its `card` does, and by its label when it has none; asks about
   * its date when the move breaks the order of the days.
   */
  async move(branch: string, action: BranchMove, card: string | null = null, station: string | null = null): Promise<void> {
    const work = this.openWork.work();
    if (!work) return;
    const check = await this.engine.outlineMoveCheck(work.id, branch, action).catch(() => null);
    const named = card ?? check?.part ?? work.nodes.find((node) => node.id === branch)?.label ?? '';
    const receipt = await this.change({ kind: 'move', branch, action });
    if (receipt) this.tell(receipt, check, named, station);
  }

  private tell(receipt: OutlineReceipt, check: OutlineMoveCheck | null, card: string, station: string | null): void {
    const { id, undo } = receipt;
    if (!id || !undo) return;
    const question = check && dayQuestion(check);
    if (question) this.asking.set({ ...question, unit: id, undo });
    else this.say(card, station, undo);
  }

  private say(card: string, station: string | null, token: string): void {
    const text = station ? fill(copy.movedTo, { card, station }) : fill(copy.movedHere, { card });
    this.notices.say({ text, icon: 'check', action: { label: copy.undo, run: () => void this.undo(token) } });
  }

  /** «Listo» on the question: the day follows the new place, or stays as the jump back it is. */
  async answer(follow: boolean): Promise<void> {
    const asking = this.asking();
    this.asking.set(null);
    if (!asking) return;
    await this.change({ kind: 'day', branch: asking.unit, day: follow ? asking.follow : asking.keep, after: asking.undo });
  }

  async takeBack(): Promise<void> {
    const asking = this.asking();
    this.asking.set(null);
    if (asking?.undo) await this.undo(asking.undo);
  }
}
