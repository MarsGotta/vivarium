import { Injectable, computed, inject, signal } from '@angular/core';
import type { AddOption, BlockEdit, BranchNode, BranchStatus, BranchView, CopyReceipt, Follow, OutsideChange, PublishReceipt, WhereWeAre, WorkView } from '../engine/bindings';
import { EngineError } from '../engine/client';
import { Engine } from '../engine/engine.service';
import { type SaveResult, SaveScheduler, type Timers } from '../rules/autosave';
import { ancestorsOf, placeToResume, visibleNodes } from '../rules/tree';
import { EditorBridge } from './editor-bridge';

export type SaveState = 'saved' | 'unsaved';

/** A branch shown in the editor; a new object each time it is loaded, so the editor knows to show it. */
export interface Loaded {
  view: BranchView;
  revision: string;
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

/** What opening the work offers to pick up, until the author follows it or chooses a branch. */
export interface Resuming {
  /** "Dónde estamos", when the work has it. */
  whereWeAre: WhereWeAre | null;
  /** The branch the editor shows below, where the author last wrote, when the work has one. */
  follow: Follow | null;
  /** What moment it was when the work was opened, in seconds since 1970. */
  now: number;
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
  private opens = 0;
  private resumeBranchOpening = Promise.resolve();
  private reads = 0;
  private publishing = false;
  private outsideDuringPublish: OutsideChange | null = null;
  private readonly branchStatus = signal<BranchStatus | null>(null);

  readonly work = signal<WorkView | null>(null);
  readonly expanded = signal<ReadonlySet<string>>(new Set());
  readonly loaded = signal<Loaded | null>(null);
  readonly saveState = signal<SaveState>('saved');
  readonly conflict = signal<Conflict | null>(null);
  readonly resume = signal<Resuming | null>(null);
  readonly focusSerial = signal(0);
  /** Counts the author's edits, so a check can notice the text changed after it read. */
  readonly editSerial = signal(0);
  readonly current = computed(() => {
    const view = this.loaded()?.view;
    return view ? { ...view, status: this.branchStatus() } : null;
  });
  readonly rows = computed(() => visibleNodes(this.work()?.nodes ?? [], this.expanded()));

  constructor() {
    this.engine.onBranchChangedOutside((change) => void this.onOutside(change)).catch(() => undefined);
    this.engine.onCloseRequested(() => void this.closeApp()).catch(() => undefined);
  }

  /**
   * Opens the work with its resume: "Dónde estamos", and the branch where the author last wrote open
   * in the editor below it. The resume itself writes nothing and remembers nothing; only what the
   * author had already typed, and not yet saved, is saved before the editor changes.
   *
   * Hide the editor while opening so the author cannot type into the branch about to be replaced.
   * Only the latest open may publish its result or reveal the previous branch on failure.
   */
  async openWork(id: string): Promise<void> {
    const open = (this.opens += 1);
    this.bridge.editor?.hide();
    try {
      const [work, resume, now] = await Promise.all([this.engine.openWork(id), this.engine.resume(id), this.engine.clockNow()]);
      const view = await this.loadResumeBranch(open, id, resume.follow);
      if (open !== this.opens) return;
      if (view === undefined || this.scheduler.unsaved || this.conflict()) {
        this.bridge.editor?.reveal();
        return;
      }
      this.showWork(work, view, { ...resume, now });
    } catch (error) {
      if (open !== this.opens) return;
      this.bridge.editor?.reveal();
      throw error;
    }
  }

  /** Loads the offered branch, returning undefined if the open was abandoned. */
  private async loadResumeBranch(open: number, workId: string, follow: Follow | null): Promise<BranchView | null | undefined> {
    if (open !== this.opens || !(await this.settle())) return undefined;

    // The engine tracks the open branch for saves. Let an earlier request finish before setting
    // that target, so it cannot change the target after this editor is shown.
    await this.resumeBranchOpening;
    if (open !== this.opens) return undefined;
    if (!follow) return null;
    const opening = this.engine.openBranch(workId, follow.branchId);
    this.resumeBranchOpening = opening.then(() => undefined, () => undefined);
    return opening;
  }

  private showWork(work: WorkView, view: BranchView | null, resume: Resuming): void {
    this.scheduler.reset();
    this.work.set(work);
    const place = placeToResume(work.nodes);
    this.expanded.set(new Set(place === null ? [] : ancestorsOf(work.nodes, place)));
    this.loaded.set(null);
    this.conflict.set(null);
    this.saveState.set('saved');
    if (view) this.show(view);
    this.resume.set(resume.whereWeAre || resume.follow ? resume : null);
  }

  /** The author followed the thread: the offer ends, and the cursor goes to the end of the branch, where they left off. */
  follow(): void {
    this.resume.set(null);
    this.focusSerial.update((count) => count + 1);
  }

  /** Saves what is unsaved, closes the work in the engine and goes back to the library. */
  async closeWork(): Promise<void> {
    if (!(await this.settle())) return;
    await this.engine.closeWork();
    this.work.set(null);
    this.loaded.set(null);
    this.resume.set(null);
  }

  async openBranch(id: string): Promise<void> {
    const work = this.work();
    if (!work) return;
    this.bridge.editor?.hide();
    if (!(await this.settle())) {
      this.bridge.editor?.reveal();
      return;
    }
    this.resume.set(null);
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
    this.resume.set(null);
    const added = await this.engine.addBranch(work.id, option.parent?.id ?? null, option.level.id);
    this.work.set(await this.engine.openWork(work.id));
    this.show(await this.engine.openBranch(work.id, added.id));
    this.focusSerial.update((count) => count + 1);
  }

  /** Flushes typing through the usual save path before asking the engine to read the saved file. */
  async copyForPublishing(workId: string, branchId: string): Promise<CopyReceipt | 'outside' | 'failed'> {
    const loaded = this.loadedBranch(workId, branchId);
    if (!loaded?.view.publishable) return 'failed';
    const settled = await this.settle();
    const current = this.loadedBranch(workId, branchId);
    if (!current) return 'failed';
    if (!settled) return this.scheduler.waitingForConflict ? 'outside' : 'failed';
    if (loaded !== current) return 'outside';
    return this.engine.copyForPublishing(workId, branchId, loaded.revision).catch((error: unknown) =>
      error instanceof EngineError && error.code === 'externalEditConflict' ? 'outside' : 'failed');
  }

  private loadedBranch(workId: string, branchId: string): Loaded | null {
    const loaded = this.loaded();
    return this.work()?.id === workId && loaded?.view.id === branchId ? loaded : null;
  }

  /** The author changed the text. */
  edited(): void {
    this.editSerial.update((count) => count + 1);
    this.scheduler.edited();
  }

  /** Saves what is unsaved before a check reads the branch, as a pause would. False when a conflict waits. */
  async flushPending(): Promise<boolean> {
    return this.settle();
  }

  /** A check may read an outside edit before the watcher. Show that revision before marking its slips. */
  async showCheckedRevision(workId: string, checked: Loaded, revision: string): Promise<Loaded | null> {
    const work = this.work();
    if (work?.id !== workId) return null;
    if (this.loaded() === checked && checked.revision !== revision && !this.scheduler.unsaved) {
      await this.reloadOutside(workId, checked).catch(() => undefined);
    }
    const loaded = this.loaded();
    return this.work() === work && loaded?.view.id === checked.view.id && loaded.revision === revision ? loaded : null;
  }

  /**
   * The engine wrote the open branch outside a save, as a fix does: `revision` is what the file holds
   * now, and the next read of the saved file, as the copy makes, starts from it.
   */
  writtenOutsideSave(branchId: string, revision: string): void {
    const loaded = this.loaded();
    if (loaded?.view.id === branchId) loaded.revision = revision;
  }

  /** Keep pending typing available for the confirmation while the publish dialog is open. */
  holdForPublish(): void {
    this.scheduler.hold();
  }

  releasePublish(): void {
    this.scheduler.release();
  }

  async publishCurrent(workId: string, branchId: string): Promise<'published' | 'outside' | 'failed'> {
    if (this.publishing) return 'failed';
    this.publishing = true;
    try {
      await this.scheduler.hold();
      return await this.confirmPublish(workId, branchId);
    } catch (error) {
      if (!(error instanceof EngineError) || error.code !== 'externalEditConflict') return 'failed';
      await this.publishConflict(workId, branchId);
      return 'outside';
    } finally {
      this.publishing = false;
      const outside = this.outsideDuringPublish;
      this.outsideDuringPublish = null;
      if (outside) void this.onOutside(outside).catch(() => undefined);
    }
  }

  private async confirmPublish(workId: string, branchId: string): Promise<'published' | 'failed'> {
    const loaded = this.loadedBranch(workId, branchId);
    const editor = this.bridge.editor;
    if (!loaded || !editor) return 'failed';
    const edits = this.scheduler.unsaved ? editor.edits() : null;
    const receipt = await this.engine.publishBranch(workId, branchId, edits, loaded.revision);
    if (this.loadedBranch(workId, branchId) !== loaded) return 'failed';
    this.showPublication(loaded, receipt);
    if (receipt.outcome === 'marked' && edits) this.acknowledgePublication(edits);
    return 'published';
  }

  private showPublication(loaded: Loaded, receipt: PublishReceipt): void {
    if (receipt.blocks) {
      this.show({ ...loaded.view, status: 'published', blocks: receipt.blocks, revision: receipt.revision });
    } else {
      loaded.revision = receipt.revision;
      this.showBranchStatus(loaded.view, 'published');
    }
  }

  private acknowledgePublication(edits: BlockEdit[]): void {
    this.bridge.editor?.acknowledge(edits);
    this.scheduler.reset();
    this.saveState.set('saved');
  }

  private async publishConflict(workId: string, branchId: string): Promise<void> {
    const loaded = this.loadedBranch(workId, branchId);
    if (!loaded) return;
    if (this.scheduler.unsaved) this.askWhichToKeep(nowInSeconds());
    else await this.reloadOutside(workId, loaded, undefined, true).catch(() => undefined);
  }

  private showBranchStatus(view: BranchView, status: BranchStatus | null): void {
    this.branchStatus.set(status);
    if (!view.publishable || !status) return;
    this.work.update((work) => {
      if (!work || !work.nodes.some((node) => node.id === view.id && node.status !== status)) return work;
      return { ...work, nodes: work.nodes.map((node) => node.id === view.id ? { ...node, status } : node) };
    });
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
    const loaded = this.loaded();
    const editor = this.bridge.editor;
    const theirs = this.conflict()?.theirs;
    if (!work || !loaded || !editor) return;
    if (!theirs) {
      // Nothing was presented to choose against: present it, and the author chooses again.
      await this.present();
      return;
    }
    const edits = editor.edits();
    try {
      const receipt = await this.engine.saveBranch(work.id, loaded.view.id, edits, { base: theirs.revision, keepMine: true });
      loaded.revision = receipt.revision;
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
    if (this.publishing) return false;
    await this.scheduler.flush();
    return !this.scheduler.unsaved && this.conflict() === null;
  }

  private show(view: BranchView): void {
    this.scheduler.reset();
    this.saveState.set('saved');
    // Load the prose and its revision together before another action can take an editor snapshot.
    this.bridge.editor?.load(view.blocks);
    this.loaded.set({ view, revision: view.revision });
    this.showBranchStatus(view, view.status);
    const nodes = this.work()?.nodes ?? [];
    this.expanded.update((open) => new Set([...open, ...ancestorsOf(nodes, view.id)]));
  }

  private async saveNow(): Promise<SaveResult> {
    const work = this.work();
    const loaded = this.loaded();
    const editor = this.bridge.editor;
    if (!work || !loaded || !editor) return 'saved';
    const edits = editor.edits();
    try {
      const receipt = await this.engine.saveBranch(work.id, loaded.view.id, edits, { base: loaded.revision });
      loaded.revision = receipt.revision;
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
    const loaded = this.loaded();
    if (!work || !loaded || change.workId !== work.id || change.branchId !== loaded.view.id) return;
    if (this.publishing) {
      this.outsideDuringPublish = change;
      return;
    }
    if (this.conflict()) {
      // The question is open and the file changed again: the question presents the newer version.
      await this.present(change.modifiedAt);
      return;
    }
    if (this.scheduler.unsaved) {
      this.askWhichToKeep(change.modifiedAt);
      return;
    }
    await this.reloadOutside(work.id, loaded, change.modifiedAt);
  }

  private async reloadOutside(workId: string, loaded: Loaded, modifiedAt?: number, afterRefusal = false): Promise<void> {
    const revision = loaded.revision;
    const fresh = await this.engine.openBranch(workId, loaded.view.id);
    if (this.loaded() !== loaded || loaded.revision !== revision || (this.publishing && !afterRefusal)) return;
    if (this.scheduler.unsaved || this.scheduler.waitingForConflict) {
      this.askWhichToKeep(modifiedAt ?? fresh.modifiedAt);
    } else if (loaded.revision !== fresh.revision) {
      this.show(fresh);
    }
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
