import { Injectable, computed, inject, signal } from '@angular/core';
import type { AddOption, BranchNode, BranchView, OutsideChange, WorkView } from '../engine/bindings';
import { EngineError } from '../engine/client';
import { Engine } from '../engine/engine.service';
import { type SaveResult, SaveScheduler, type Timers } from '../rules/autosave';
import { ancestorsOf, placeToResume, visibleNodes } from '../rules/tree';
import { EditorBridge } from './editor-bridge';

export type SaveState = 'saved' | 'unsaved';

/** A branch shown in the editor; a new object each time it is loaded, so the editor knows to show it. */
export interface Loaded {
  view: BranchView;
  serial: number;
}

/** The author's text and the file disagree: another program changed the file. */
export interface Conflict {
  /** When the other program last changed the file, in seconds since 1970. */
  modifiedAt: number;
  /** The other program's version the question presents: the file as it was when the question last read it; null when it could not be read. */
  theirs: BranchView | null;
  /** Whether the question shows what differs between the two versions: it does when it opens, and again when the file changes. */
  differences: boolean;
}

const WINDOW_TIMERS: Timers = {
  set: (callback, milliseconds) => window.setTimeout(callback, milliseconds),
  clear: (handle) => window.clearTimeout(handle as number),
};

const nowInSeconds = (): number => Math.floor(Date.now() / 1000);

/** The open work: its tree, the branch in the editor, saving, and the question when a file changes outside. */
@Injectable({ providedIn: 'root' })
export class WorkStore {
  private readonly engine = inject(Engine);
  private readonly bridge = inject(EditorBridge);
  private readonly scheduler = new SaveScheduler(() => this.saveNow(), WINDOW_TIMERS);
  private serial = 0;
  private reads = 0;

  readonly work = signal<WorkView | null>(null);
  readonly expanded = signal<ReadonlySet<string>>(new Set());
  readonly loaded = signal<Loaded | null>(null);
  readonly saveState = signal<SaveState>('saved');
  readonly conflict = signal<Conflict | null>(null);
  readonly focusSerial = signal(0);
  readonly current = computed(() => this.loaded()?.view ?? null);
  readonly rows = computed(() => visibleNodes(this.work()?.nodes ?? [], this.expanded()));

  constructor() {
    this.engine.onBranchChangedOutside((change) => void this.onOutside(change)).catch(() => undefined);
    this.engine.onCloseRequested(() => void this.closeApp()).catch(() => undefined);
  }

  async openWork(id: string): Promise<void> {
    const work = await this.engine.openWork(id);
    this.scheduler.reset();
    this.work.set(work);
    const place = placeToResume(work.nodes);
    this.expanded.set(new Set(place === null ? [] : ancestorsOf(work.nodes, place)));
    this.loaded.set(null);
    this.conflict.set(null);
    this.saveState.set('saved');
  }

  /** Saves what is unsaved, closes the work in the engine and goes back to the library. */
  async closeWork(): Promise<void> {
    if (!(await this.settle())) return;
    await this.engine.closeWork();
    this.work.set(null);
    this.loaded.set(null);
  }

  async openBranch(id: string): Promise<void> {
    const work = this.work();
    if (!work) return;
    this.bridge.editor?.hide();
    if (!(await this.settle())) {
      this.bridge.editor?.reveal();
      return;
    }
    const view = await this.engine.openBranch(work.id, id).catch((error: unknown) => {
      this.bridge.editor?.reveal();
      throw error;
    });
    this.show(view);
  }

  /** A row was chosen: containers open out, and the branch opens in the editor. */
  async activate(node: BranchNode): Promise<void> {
    if (node.container) this.expand(node.id);
    await this.openBranch(node.id);
  }

  toggle(id: string): void {
    this.expanded.update((open) => {
      const next = new Set(open);
      if (!next.delete(id)) next.add(id);
      return next;
    });
  }

  expand(id: string): void {
    this.expanded.update((open) => new Set(open).add(id));
  }

  collapse(id: string): void {
    this.expanded.update((open) => {
      const next = new Set(open);
      next.delete(id);
      return next;
    });
  }

  optionsAround(): Promise<AddOption[]> {
    const work = this.work();
    return work ? this.engine.addOptions(work.id, this.current()?.id ?? null) : Promise.resolve([]);
  }

  /** Adds a branch where the option says, shows it in the editor and puts the caret in it. */
  async addBranch(option: AddOption): Promise<void> {
    const work = this.work();
    if (!work || !(await this.settle())) return;
    const added = await this.engine.addBranch(work.id, option.parent?.id ?? null, option.level.id);
    this.work.set(await this.engine.openWork(work.id));
    this.show(await this.engine.openBranch(work.id, added.id));
    this.focusSerial.update((count) => count + 1);
  }

  /** The author changed the text. */
  edited(): void {
    this.scheduler.edited();
  }

  /** The author chose the other program's version: the editor shows it and the text the author typed is let go. */
  async followOutside(): Promise<void> {
    const work = this.work();
    const view = this.current();
    if (!work || !view) return;
    const fresh = await this.engine.openBranch(work.id, view.id);
    this.conflict.set(null);
    this.show(fresh);
  }

  /**
   * The author chose their own version: it is written over the other program's version that the
   * question presents, and over no other. If the file holds anything else by then, nothing is written
   * and the question presents what it holds now, with the differences open.
   */
  async keepMine(): Promise<void> {
    const work = this.work();
    const view = this.current();
    const editor = this.bridge.editor;
    const theirs = this.conflict()?.theirs;
    if (!work || !view || !editor) return;
    if (!theirs) {
      // Nothing was presented to choose against: present it, and the author chooses again.
      await this.present();
      return;
    }
    const edits = editor.edits();
    try {
      await this.engine.saveBranch(work.id, view.id, edits, theirs.revision);
    } catch (error) {
      if (error instanceof EngineError && error.code === 'externalEditConflict') await this.present();
      else this.saveState.set('unsaved');
      return;
    }
    editor.acknowledge(edits);
    this.conflict.set(null);
    this.scheduler.reset();
    this.saveState.set('saved');
  }

  /** The author asked to see, or to stop seeing, what differs between the two versions. */
  showDifferences(shown: boolean): void {
    this.conflict.update((open) => (open ? { ...open, differences: shown } : open));
  }

  /** The app is closing: what is unsaved is saved first, and the window stays open when it cannot be. */
  private async closeApp(): Promise<void> {
    if (await this.settle()) await this.engine.confirmClose();
  }

  /** Saves what is unsaved. False when something is left that must not be lost by leaving. */
  private async settle(): Promise<boolean> {
    await this.scheduler.flush();
    return !this.scheduler.unsaved && this.conflict() === null;
  }

  private show(view: BranchView): void {
    this.scheduler.reset();
    this.saveState.set('saved');
    this.serial += 1;
    this.loaded.set({ view, serial: this.serial });
    const nodes = this.work()?.nodes ?? [];
    this.expanded.update((open) => new Set([...open, ...ancestorsOf(nodes, view.id)]));
  }

  private async saveNow(): Promise<SaveResult> {
    const work = this.work();
    const view = this.current();
    const editor = this.bridge.editor;
    if (!work || !view || !editor) return 'saved';
    const edits = editor.edits();
    try {
      await this.engine.saveBranch(work.id, view.id, edits, null);
    } catch (error) {
      return this.saveRefused(error);
    }
    editor.acknowledge(edits);
    this.saveState.set('saved');
    return 'saved';
  }

  private saveRefused(error: unknown): SaveResult {
    if (error instanceof EngineError && error.code === 'externalEditConflict') {
      this.askWhichToKeep(nowInSeconds());
      return 'conflict';
    }
    this.saveState.set('unsaved');
    return 'failed';
  }

  private async onOutside(change: OutsideChange): Promise<void> {
    const work = this.work();
    const view = this.current();
    if (!work || !view || change.workId !== work.id || change.branchId !== view.id) return;
    if (this.conflict()) {
      // The question is open and the file changed again: the question presents the newer version.
      await this.present(change.modifiedAt);
      return;
    }
    if (this.scheduler.unsaved) {
      this.askWhichToKeep(change.modifiedAt);
      return;
    }
    const fresh = await this.engine.openBranch(work.id, view.id);
    if (this.scheduler.unsaved) this.askWhichToKeep(change.modifiedAt);
    else this.show(fresh);
  }

  private askWhichToKeep(modifiedAt: number): void {
    this.scheduler.pause();
    void this.present(modifiedAt);
  }

  /**
   * Reads the other program's version as the file holds it now and puts it in the question, which
   * opens only once there is something to present, and opens showing both versions. A version that
   * differs from the one the question presented is shown at once, with the differences open, so that
   * no choice is made against a version the author has not been shown.
   */
  private async present(modifiedAt?: number): Promise<BranchView | null> {
    const work = this.work();
    const view = this.current();
    if (!work || !view) return null;
    this.reads += 1;
    const read = this.reads;
    const theirs = await this.engine.peekBranch(work.id, view.id).catch(() => null);
    if (read === this.reads && this.current()?.id === view.id) this.conflict.set(this.questionAbout(theirs, modifiedAt));
    return theirs;
  }

  /** The question as it stands once the other program's version is `theirs`. */
  private questionAbout(theirs: BranchView | null, modifiedAt: number | undefined): Conflict {
    const before = this.conflict();
    const times = [theirs?.modifiedAt, modifiedAt, before?.modifiedAt];
    return {
      modifiedAt: times.find((time) => time !== undefined) ?? nowInSeconds(),
      theirs,
      differences: before === null || before.differences || this.isNewer(theirs),
    };
  }

  /** Whether `theirs` is not the version the open question presents. */
  private isNewer(theirs: BranchView | null): boolean {
    return this.conflict()?.theirs?.revision !== theirs?.revision;
  }
}
