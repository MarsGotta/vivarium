import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import type { IndexedCraft, NormKind, NormSlip } from '../engine/bindings';
import { EngineError } from '../engine/client';
import { Engine } from '../engine/engine.service';
import { ConsistencyStore } from './consistency.store';
import { EditorBridge } from './editor-bridge';
import { type Loaded, WorkStore } from './work.store';

/** The check of one branch: the bytes it read, the slips it found, and whether the text has moved on. */
interface NormState {
  loaded: Loaded;
  checkedAt: number;
  slips: NormSlip[];
  craft: IndexedCraft;
  /** Whether the engine wrote the check to the decision log. */
  recorded: boolean;
  stale: boolean;
}

/**
 * The norm check: "Comprobar" reads the branch as saved and marks its slips; "Arreglar" fixes them in
 * one change the author can undo. The engine records every check in the work's decision log. Any edit
 * after the check, or a change from outside, makes the result stale; opening another branch closes it.
 */
@Injectable({ providedIn: 'root' })
export class NormStore {
  private readonly engine = inject(Engine);
  private readonly work = inject(WorkStore);
  private readonly consistency = inject(ConsistencyStore);
  private readonly bridge = inject(EditorBridge);

  private readonly state = signal<NormState | null>(null);

  /** Whether the check panel is open. */
  readonly open = computed(() => this.state() !== null);
  /** Whether the part changed since the check, so the panel asks for a new check and offers no fix. */
  readonly stale = computed(() => this.state()?.stale ?? false);
  /** The slips still on offer: none once the result is stale. */
  readonly slips = computed(() => {
    const current = this.state();
    return current !== null && !current.stale ? current.slips : [];
  });
  /** How many slips the check found, for the panel's line and its fix button. */
  readonly count = computed(() => this.slips().length);
  /** The slip «Uno a uno» is on, by its position in the list; null while the author is not going through them. */
  private readonly position = signal<number | null>(null);
  readonly step = computed(() => {
    const at = this.position();
    const total = this.count();
    return at === null || total === 0 ? null : Math.min(at, total - 1);
  });

  /** Whether the check could not be written to the decision log, so the panel says so. A stale result says nothing. */
  readonly unrecorded = computed(() => {
    const current = this.state();
    return current !== null && !current.stale && !current.recorded;
  });

  /** The craft of the checked part (rhythm, dialogue, what repeats), computed in the engine without AI. */
  readonly craft = computed(() => this.state()?.craft ?? null);

  constructor() {
    // The author edited the text: the check no longer describes what is on screen.
    effect(() => {
      this.work.editSerial();
      untracked(() => this.markStale());
    });
    // A branch was loaded: another one closes the check, the same one reloading means it changed.
    effect(() => {
      const loaded = this.work.loaded();
      untracked(() => this.onLoaded(loaded));
    });
  }

  /** "Comprobar": save any typing not yet saved, then check the part as saved. The engine records the check. */
  async check(): Promise<void> {
    const work = this.work.work();
    const loaded = this.work.loaded();
    if (!work || !loaded) return;
    if (!(await this.work.flushPending())) return;
    if (this.work.work()?.id !== work.id || this.work.loaded() !== loaded) return;
    // The check is async; the author may type before the result arrives. Capture the editor's
    // revision here so a late result is dropped when the text has moved on.
    const checkedAt = this.work.editSerial();
    this.position.set(null);
    const checked = await this.runCheck(work.id, loaded, checkedAt);
    // A kit with no consistency lens (a poem keeps no facts to hold against the text) has no such pass to start.
    if (checked?.view.publishable && work.reviewLenses.some((lens) => lens.consistency)) void this.consistency.start(work.id, checked);
  }

  /** «Comprobar la consistencia»: the AI reads the checked part against what was published, when the author asks for it. */
  async checkConsistency(): Promise<void> {
    const work = this.work.work();
    const current = this.state();
    if (!work || !current || current.stale || !current.loaded.view.publishable) return;
    await this.consistency.start(work.id, current.loaded);
  }

  /** «Uno a uno»: the first slip is marked and brought into view; «Siguiente» and «Anterior» move to the others. */
  oneByOne(): void {
    if (this.count() === 0) return;
    this.position.set(0);
    this.show();
  }

  /** The next slip, and the first again after the last. */
  next(): void {
    this.moveBy(1);
  }

  /** The previous slip, and the last after the first. */
  previous(): void {
    this.moveBy(-1);
  }

  /** The author is done going through them: the underlines stay, none of them is the current one. */
  endSteps(): void {
    this.position.set(null);
    this.show();
  }

  private moveBy(delta: number): void {
    const at = this.step();
    const total = this.count();
    if (at === null || total === 0) return;
    this.position.set((at + delta + total) % total);
    this.show();
  }

  /** The kind and the change of the slip the author is on: «Raya de diálogo: «-Esta» → «—Esta»». */
  readonly change = signal<{ kind: NormKind; before: string; after: string } | null>(null);

  private show(): void {
    const current = this.state();
    if (!current || current.stale) return;
    const step = this.step();
    this.bridge.editor?.markNorm(current.slips, step);
    const slip = step === null ? undefined : current.slips[step];
    const change = slip ? this.bridge.editor?.normChange(slip) : null;
    this.change.set(slip && change ? { kind: slip.kind, ...change } : null);
  }

  /**
   * "Arreglar": fix every slip over the bytes the check read, then read the part again. A stale result
   * is never fixed: typing not yet saved would leave the file's revision unchanged, so only this guard
   * keeps the old offsets off the new text. The engine's own revision check covers outside changes. With `only`, the position
   * of one slip in the list, that slip alone is fixed and «Uno a uno» goes on from where it was.
   */
  async fix(only: number | null = null): Promise<void> {
    // Another operation on the part (a save, a restore) is running: the fix is made as soon as it ends, not dropped.
    if (!this.work.editorFree() && !(await this.work.untilEditorFree())) return;
    const ready = this.fixable();
    if (!ready) return;
    const { current, work, editor } = ready;
    const { loaded } = current;
    const branchId = loaded.view.id;
    const edits = this.work.editSerial();
    const slips = this.toFix(current, only);
    if (slips.length === 0) return;
    // One slip goes as the check gave it, so the engine finds that very one again: a position in the list could name another after a rule changed.
    const fix = { placements: editor.normCommentPlacements(slips), only: only === null ? null : (slips[0] ?? null) };
    // Autosave waits from the engine's write to the editor's change, so a save cannot cross the fix. Typing is not stopped: a key
    // typed meanwhile keeps the editor's text, the result goes stale and the next save writes what the author typed.
    let fixed = false;
    await this.work.whileEngineWrites(async () => {
      if (this.textMovedOn(current, edits) || this.bridge.editor !== editor) return;
      const receipt = await this.engine.fixNorm(work.id, branchId, loaded.revision, fix).catch((error: unknown) => this.fixRefused(error));
      if (!receipt) return;
      // The file holds the fix now, so the editor's base moves to it either way: the next save is not an outside edit.
      this.work.writtenOutsideSave(branchId, receipt.revision, receipt.readingMinutes);
      // Apply it to the editor only while the editor still holds the very text the check read: another part reuses the
      // block ids, and the old slips would land on the wrong characters.
      if (this.textMovedOn(current, edits) || this.bridge.editor !== editor) {
        this.markStale();
        return;
      }
      editor.applyNormFix(slips);
      fixed = true;
    });
    if (fixed) await this.checkAgain(work.id, loaded, edits, only);
  }

  /** What a fix needs: a fresh result for the text the editor holds, a work and the editor; nothing when any is missing. */
  private fixable(): { current: NormState; work: NonNullable<ReturnType<WorkStore['work']>>; editor: NonNullable<EditorBridge['editor']> } | null {
    const current = this.state();
    const work = this.work.work();
    const editor = this.bridge.editor;
    if (!current || current.stale || !work || !editor || this.textMovedOn(current, current.checkedAt)) return null;
    return { current, work, editor };
  }

  /** The slips a fix takes: all of them, or the one `only` names in the check's list. */
  private toFix(current: NormState, only: number | null): NormSlip[] {
    return only === null ? current.slips : current.slips.slice(only, only + 1);
  }

  /** The part is read again after a fix; going one by one goes on from where it was, and a fix of all of them ends it. */
  private async checkAgain(workId: string, loaded: Loaded, edits: number, only: number | null): Promise<void> {
    if (only === null) this.position.set(null);
    await this.runCheck(workId, loaded, edits);
  }

  /** A fix the engine refused: an outside change makes the result stale; anything else leaves it as it was. */
  private fixRefused(error: unknown): null {
    if (error instanceof EngineError && error.code === 'externalEditConflict') this.markStale();
    return null;
  }

  /** Whether the editor no longer holds the text the check read: another result, another part, a reload or an edit. */
  private textMovedOn(current: NormState, edits: number): boolean {
    return (
      this.state() !== current ||
      this.work.loaded() !== current.loaded ||
      this.work.editSerial() !== edits
    );
  }

  /** The panel's close button. */
  close(): void {
    this.position.set(null);
    this.state.set(null);
    this.bridge.editor?.clearNorm();
  }

  private async runCheck(workId: string, checked: Loaded, checkedAt: number): Promise<Loaded | undefined> {
    const report = await this.engine.checkNorm(workId, checked.view.id).catch(() => null);
    if (!report || this.work.current()?.id !== checked.view.id) return;
    // The author may have typed while the check ran: the result belongs to the text as it was,
    // and accepting it would offer fixes with offsets that no longer match.
    if (this.work.editSerial() !== checkedAt) {
      this.markStale();
      return;
    }
    const loaded = await this.work.showCheckedRevision(workId, checked, report.revision);
    if (!loaded || this.work.loaded() !== loaded || this.work.editSerial() !== checkedAt) {
      this.markStale();
      return;
    }
    this.state.set({ loaded, checkedAt, slips: report.slips, craft: report.craft, recorded: report.recorded, stale: false });
    this.show();
    return loaded;
  }

  private markStale(): void {
    const current = this.state();
    if (!current || current.stale) return;
    this.position.set(null);
    this.state.set({ ...current, stale: true });
    this.bridge.editor?.clearNorm();
  }

  private onLoaded(loaded: Loaded | null): void {
    const current = this.state();
    if (!current) return;
    if (!loaded || loaded.view.id !== current.loaded.view.id) this.close();
    else if (loaded !== current.loaded) this.markStale();
  }
}
