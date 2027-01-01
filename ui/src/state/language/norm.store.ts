import { Injectable, computed, effect, inject, signal, untracked } from '@angular/core';
import type { SpellingTarget } from '../../editor/spelling-marks';
import type { IndexedCraft, NormSlip } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { isPlain } from '../../rules/language/correction';
import { type PassagePiece, passageNow } from '../../rules/writing/passage';
import { EditorBridge } from '../writing/editor-bridge';
import { SpellingStore } from './spelling.store';
import { EditorSessionStore, type Loaded } from '../writing/editor-session.store';
import { OpenWorkStore } from '../tree/open-work.store';

/** What the check read of the open part, and the edit of the author it belongs to. */
interface NormState {
  readonly loaded: Loaded;
  readonly serial: number;
  readonly slips: readonly NormSlip[];
  readonly craft: IndexedCraft;
  /** Whether the engine wrote the check to the decision log. */
  readonly recorded: boolean;
}

/** One of the things «Uno a uno» goes through, with the sentence it is in. */
export type NormStep = { readonly passage: readonly PassagePiece[]; readonly key: string } & (
  | { readonly kind: 'spelling'; readonly target: SpellingTarget; readonly correction: string }
  | { readonly kind: 'norm'; readonly slip: NormSlip });

const nameOf = (kind: string, passage: readonly PassagePiece[]): string => `${kind}:${passageNow(passage)}`;

/**
 * «Revisar», what needs no AI: the misspellings, the slips of the norm and the craft of the open part, read at once when the
 * panel opens and again by itself each time the text is saved. «Arreglar» corrects them in one change the author can undo.
 * Another branch closes the panel.
 */
@Injectable({ providedIn: 'root' })
export class NormStore {
  private readonly engine = inject(Engine);
  private readonly session = inject(EditorSessionStore);
  private readonly openWork = inject(OpenWorkStore);
  private readonly spelling = inject(SpellingStore);
  private readonly bridge = inject(EditorBridge);

  private readonly state = signal<NormState | null>(null);
  private readonly corrections = signal<readonly { target: SpellingTarget; correction: string }[]>([]);
  /** What she said «Dejar así» to, for as long as the app is open. */
  private readonly left = signal<ReadonlySet<string>>(new Set());
  private readonly position = signal<number | null>(null);
  /** A correction is on its way to the file. */
  readonly fixing = signal(false);
  /** The last correction could not be made; the text is as it was. */
  readonly failed = signal(false);
  private round = 0;
  /** The reading that counts now. */
  private latest: Promise<boolean> = Promise.resolve(false);

  /** Whether the panel is open. */
  readonly open = computed(() => this.state() !== null);
  /** The craft of the part (rhythm, dialogue, what repeats), computed in the engine without AI. */
  readonly craft = computed(() => this.state()?.craft ?? null);
  /** Whether the check she asked for could not be written to the decision log, so the panel says so. */
  readonly unrecorded = computed(() => this.state()?.recorded === false);
  /** Nothing is corrected in a part whose text is locked, or while an earlier version is on screen. */
  readonly canFix = computed(() => !this.session.locked() && !this.session.reading());

  private readonly spelled = computed<readonly NormStep[]>(() => this.corrections().flatMap(({ target, correction }) => {
    const passage = this.bridge.editor?.norm.spelledPassage(target, correction);
    return passage ? [{ kind: 'spelling', target, correction, passage, key: nameOf('spelling', passage) } as const] : [];
  }));
  private readonly norms = computed<readonly NormStep[]>(() => (this.state()?.slips ?? []).flatMap((slip) => {
    const passage = this.bridge.editor?.norm.passage(slip);
    return passage ? [{ kind: 'norm', slip, passage, key: nameOf(slip.kind, passage) } as const] : [];
  }));
  /** Everything there is to correct, the misspellings first, without what she left as it is. */
  readonly steps = computed(() => [...this.spelled(), ...this.norms()].filter(({ key }) => !this.left().has(key)));
  /** How many slips of the norm there are. */
  readonly slips = computed(() => this.steps().filter(({ kind }) => kind === 'norm').length);
  /** How many misspellings there are: also the ones the checker has no correction for. */
  readonly misspelled = computed(() => {
    const left = this.spelled().filter(({ key }) => this.left().has(key)).length;
    return Math.max(0, this.spelling.pending() - left);
  });
  /** What one press corrects: every slip of the norm, and the misspellings that are plainly a slip of a common word. */
  readonly plain = computed(() => this.steps().filter((step) => step.kind === 'norm' || isPlain(step.target.word, step.correction)));
  /** What «Uno a uno» is on, by its place in the list; null while she is not going through them. */
  readonly at = computed(() => {
    const [at, total] = [this.position(), this.steps().length];
    return at === null || total === 0 ? null : Math.min(at, total - 1);
  });

  constructor() {
    // What she types ends «Uno a uno», so that nothing moves the text under her hands.
    effect(() => {
      this.session.editSerial();
      untracked(() => this.typed());
    });
    // The text was saved: the panel reads it again by itself.
    effect(() => {
      this.session.savedSerial();
      untracked(() => { if (this.open()) void this.read(false); });
    });
    effect(() => {
      const loaded = this.session.loaded();
      untracked(() => this.onLoaded(loaded));
    });
    effect(() => {
      this.spelling.marked();
      if (this.open()) untracked(() => void this.loadCorrections());
    });
    effect(() => this.draw());
  }

  /** «Revisar»: saves any typing not yet saved and reads the part. The engine notes that she asked. */
  async show(): Promise<void> {
    this.position.set(null);
    if (await this.session.flushPending()) await this.read(true);
  }

  /** The panel's close button. */
  close(): void {
    this.round += 1;
    this.latest = Promise.resolve(false);
    this.position.set(null);
    this.state.set(null);
    this.failed.set(false);
    this.bridge.editor?.norm.clear();
  }

  /** «Uno a uno»: the first one is marked and brought into view. */
  oneByOne(): void {
    if (this.steps().length) this.position.set(0);
  }

  /** She is done going through them. */
  endSteps(): void {
    this.position.set(null);
  }

  /** «Dejar así»: what she is on stays as she wrote it, and the next one comes. */
  leave(): void {
    const step = this.steps()[this.at() ?? -1];
    if (!step) return;
    this.left.update((left) => new Set(left).add(step.key));
    if (!this.steps().length) this.endSteps();
  }

  /** «Arreglar»: only what she is on, and the next one comes. */
  async fixCurrent(): Promise<void> {
    const at = this.at();
    const step = this.steps()[at ?? -1];
    if (!step) return;
    await this.fix(({ key }) => key === step.key);
    this.position.set(this.steps().length ? at : null);
  }

  /** «Arreglar los N», and «Arreglar las que quedan»: all that is plain, in one change that is undone at once. */
  async fixAll(): Promise<void> {
    this.endSteps();
    const plain = new Set(this.plain().map(({ key }) => key));
    await this.fix(({ key }) => plain.has(key));
  }

  /**
   * Corrects over the bytes the check read. The engine writes what the norm changes; the corrected words are the editor's own
   * edit, in the same step of its history. Its revision check covers a change from outside.
   */
  private async fix(chosen: (step: NormStep) => boolean): Promise<void> {
    if (!this.canFix() || this.fixing()) return;
    this.fixing.set(true);
    this.failed.set(false);
    try {
      this.failed.set(!(await this.correct(chosen)));
    } catch {
      this.failed.set(true);
    } finally {
      this.fixing.set(false);
    }
  }

  /** Whether what was chosen is corrected now: nothing left to correct counts too. */
  private async correct(chosen: (step: NormStep) => boolean): Promise<boolean> {
    if (!(await this.settled())) return false;
    const { state, editor } = { state: this.state(), editor: this.bridge.editor };
    const work = this.openWork.work();
    if (!state || !editor || !work) return false;
    const steps = this.steps().filter(chosen);
    const slips = steps.flatMap((step) => (step.kind === 'norm' ? [step.slip] : []));
    const words = steps.flatMap((step) => (step.kind === 'spelling' ? [step] : []));
    if (!steps.length) return true;
    let done = false;
    const whole = slips.length === state.slips.length;
    // Autosave waits from the engine's write to the editor's change, so a save cannot cross the fix. Typing is not stopped: a key
    // typed meanwhile keeps the editor's text, and the next save writes what the author typed.
    await this.session.settled(async () => {
      if (this.movedOn(state) || (slips.length && !(await this.writeNorm(work.id, state, slips, whole)))) return;
      // Applied only while the editor still holds the very text the check read: another part reuses the block ids.
      if (this.movedOn(state) || this.bridge.editor !== editor) return;
      editor.norm.applyFix(slips, words);
      done = true;
    }, 'keepTyping');
    if (!words.length) await this.read(false);
    return done;
  }

  private async writeNorm(workId: string, state: NormState, slips: readonly NormSlip[], whole: boolean): Promise<boolean> {
    const branchId = state.loaded.view.id;
    const placements = this.bridge.editor?.norm.commentPlacements(slips) ?? [];
    const receipt = await this.engine.fixNorm(workId, branchId, state.loaded.revision, { placements, only: whole ? null : slips })
      .catch((error: unknown) => {
        if (error instanceof EngineError && error.code === 'externalEditConflict') void this.read(false);
        return null;
      });
    // The file holds the fix now, so the editor's base moves to it: the next save is not an outside edit.
    if (receipt) this.session.writtenOutsideSave(branchId, receipt.revision, receipt.readingMinutes);
    return receipt !== null;
  }

  /** The panel describes the text on screen: what was typed since is saved and read first. False when that cannot be. */
  private async settled(): Promise<boolean> {
    if (!(await this.session.untilEditorFree())) return false;
    const state = this.state();
    if (state && !this.movedOn(state)) return true;
    return (await this.session.flushPending()) && (await this.read(false));
  }

  private movedOn(state: NormState): boolean {
    return this.session.loaded() !== state.loaded || this.session.editSerial() !== state.serial;
  }

  /** Reads the saved part. When another reading takes its place meanwhile, as a save starts one by itself, that one answers for both. */
  private async read(noted: boolean): Promise<boolean> {
    let turn = (this.latest = this.readOnce(noted));
    let kept = await turn;
    while (this.latest !== turn) {
      turn = this.latest;
      kept = await turn;
    }
    return kept;
  }

  /** A result that comes after more typing, or after another reading, is let go: the next save reads again. */
  private async readOnce(noted: boolean): Promise<boolean> {
    const round = (this.round += 1);
    const [work, checked, serial] = [this.openWork.work(), this.session.loaded(), this.session.editSerial()];
    if (!work || !checked || this.session.savedSerial() !== serial) return false;
    const report = await this.engine.checkNorm(work.id, checked.view.id, noted).catch(() => null);
    if (!report || round !== this.round) return false;
    const loaded = await this.session.showCheckedRevision(work.id, checked, report.revision);
    if (!loaded || round !== this.round) return false;
    return this.keep({ loaded, serial, slips: report.slips, craft: report.craft, recorded: report.recorded }, noted);
  }

  /** What was read is shown while it is still what she sees. */
  private keep(next: NormState, noted: boolean): boolean {
    if (this.movedOn(next)) return false;
    // Only the check she asked for is noted: the ones that follow keep what that one said.
    this.state.set(noted ? next : { ...next, recorded: this.state()?.recorded ?? true });
    return true;
  }

  /** How many misspellings and slips the open part has, asked for outside the panel; nothing when they cannot be read. */
  async count(branchId: string): Promise<{ misspelled: number; slips: number }> {
    const work = this.openWork.work();
    if (!work || this.session.loaded()?.view.id !== branchId) return { misspelled: 0, slips: 0 };
    if (this.open()) return { misspelled: this.misspelled(), slips: this.slips() };
    const report = await this.engine.checkNorm(work.id, branchId, false).catch(() => null);
    return { misspelled: this.spelling.pending(), slips: report?.slips.length ?? 0 };
  }

  /** The correction of each marked word, asked of the checker once a word. */
  private async loadCorrections(): Promise<void> {
    const editor = this.bridge.editor;
    const found = await Promise.all((editor?.spelling.targets() ?? []).map(async (target) => ({ target, correction: await this.spelling.correction(target.word) })));
    if (editor !== this.bridge.editor) return;
    this.corrections.set(found.flatMap(({ target, correction }) => (correction === null ? [] : [{ target, correction }])));
  }

  /** Underlines the slips, with what she is on apart and in view. */
  private draw(): void {
    const state = this.state();
    const step = this.steps()[this.at() ?? -1];
    const slips = this.steps().flatMap((item) => (item.kind === 'norm' ? [item.slip] : []));
    if (!state || untracked(() => this.movedOn(state))) return;
    this.bridge.editor?.norm.mark(slips, !step ? null : step.kind === 'norm' ? step.slip : step.target);
  }

  private typed(): void {
    const state = this.state();
    if (state && this.session.editSerial() !== state.serial) this.endSteps();
  }

  private onLoaded(loaded: Loaded | null): void {
    const state = this.state();
    if (!state) return;
    if (!loaded || loaded.view.id !== state.loaded.view.id) this.close();
    else if (loaded !== state.loaded) void this.read(false);
  }
}
