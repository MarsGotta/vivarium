import { Injectable, computed, inject, signal, type WritableSignal } from '@angular/core';
import type { Block, BlockEdit, BranchStatus, BranchView, MetricsDraft, PartCoverView } from '../../engine/bindings';
import { EngineError } from '../../engine/error';
import { Engine } from '../../engine/engine.service';
import { documentName } from '../../rules/documents/outline-views';
import { WINDOW_TIMERS } from '../../rules/writing/autosave';
import { type Conflict, OpenPart, type PartPorts, type PendingText, type Saved, type SaveState } from '../../rules/writing/open-part';
import { TypingSignal } from '../../rules/writing/typing-signal';
import { HeldForms } from '../library/held-forms';
import { RootStore } from '../roots/root.store';
import { OpenWorkStore } from '../tree/open-work.store';
import { EditorBridge } from './editor-bridge';

/** What became of a write on the saved part: another program changed the file, the engine refused it, or nothing could be written. */
export type Written = 'done' | 'outside' | 'failed' | EngineError;

/** A branch shown in the editor; a new object each time it is loaded, so the editor knows to show it. */
export class Loaded {
  readonly workId: string;
  readonly view: BranchView;
  readonly readingMinutes: WritableSignal<number>;
  /** The planned delivery day of the branch, as the engine last wrote or read it. */
  readonly planned: WritableSignal<string | null>;
  /** The header image above the part's text: no part of the prose, so it can change on any part. */
  readonly cover: WritableSignal<PartCoverView | null>;
  /** Whether its text changed after she approved it, and she has not said yet what it is now. */
  readonly reopened: WritableSignal<boolean>;
  /** Which opening of a text this is: the same number while the text stays in front, read again or taken to another place. */
  readonly opening: number;
  private readonly held: Set<string>;
  private now: string;

  constructor(view: BranchView, workId: string, opening: number) {
    this.workId = workId;
    this.view = view;
    this.opening = opening;
    this.readingMinutes = signal(view.readingMinutes);
    this.planned = signal(view.planned);
    this.cover = signal(view.cover);
    this.reopened = signal(view.reopened);
    this.held = new Set([view.revision]);
    this.now = view.revision;
  }

  /** A token for the bytes the file holds, as this branch was last read or saved. */
  get revision(): string {
    return this.now;
  }

  set revision(revision: string) {
    this.now = revision;
    this.held.add(revision);
  }

  /** The same text and what is known of it, at the place its file has now. */
  movedTo(id: string): Loaded {
    const loaded = new Loaded({ ...this.view, id }, this.workId, this.opening);
    for (const revision of this.held) loaded.held.add(revision);
    loaded.now = this.now;
    loaded.readingMinutes.set(this.readingMinutes());
    loaded.planned.set(this.planned());
    loaded.cover.set(this.cover());
    loaded.reopened.set(this.reopened());
    return loaded;
  }

  /** Whether the file held these bytes since the branch was loaded: the editor numbers its blocks the same way since then. */
  heldSinceRead(revision: string): boolean {
    return this.held.has(revision);
  }
}

/** A version of the open branch, read in place of the editor. */
export interface Reading {
  id: string;
  /** What the bar calls it: "Automática · hoy, 14:20". */
  name: string;
  /** Its prose, once read. */
  blocks: Block[] | null;
  /** Why nothing can be done from here: the version could not be read, or could not be recovered. */
  issue: 'unreadable' | 'notRestored' | null;
}

/** What stands beside the open text. It is told of it at once, before anything else is done with it, of what it follows. */
export interface BesideText {
  /** A text went in the editor, `same` when it was there already; null when none stays. */
  shown?(view: BranchView | null, same: boolean): void;
  /** The file of the open text changed: `text` when the engine changed its words outside a save. */
  written?(text: boolean): void;
  /** The author changed the text. */
  edited?(): void;
  /** A root the text may name went to another group. */
  rootMoved?(): void;
}

/**
 * The open part and the session of its editor: what is in front, how it is saved, what is asked when another program changes its
 * file, and the one door for whoever has to write with the text at rest. It knows nothing of what stands beside the text.
 */
@Injectable({ providedIn: 'root' })
export class EditorSessionStore {
  private readonly engine = inject(Engine);
  private readonly roots = inject(RootStore);
  private readonly open = inject(OpenWorkStore);
  private readonly bridge = inject(EditorBridge);
  private readonly forms = inject(HeldForms);
  /** Up to where the text of the open part is saved, and what is done when another program changes its file. */
  private readonly text = new OpenPart<Loaded>(this.partPorts(), WINDOW_TIMERS);
  /** Tells the engine she is still typing, lightly, so a version waits for her pause. */
  private readonly typing = new TypingSignal(() => void this.engine.stillTyping().catch(() => undefined));
  private readonly beside: BesideText[] = [];
  private openings = 0;
  private publishing = false;
  private editorTransition: Promise<unknown> | null = null;
  private readonly changingEditor = signal(false);
  /** An operation holds the text: nothing can be typed until it ends. */
  private readonly frozen = signal(false);
  readonly editorBusy = this.changingEditor.asReadonly();
  private readonly branchStatus = signal<BranchStatus | null>(null);
  /** The part whose approved or published text the author unlocked, for as long as it stays open. */
  private readonly unlockedBranch = signal<string | null>(null);
  private readonly part = signal<Loaded | null>(null);
  readonly loaded = this.part.asReadonly();
  private readonly versionRead = signal<Reading | null>(null);
  /** The version of the open part that is read in place of the editor, when one is. */
  readonly reading = this.versionRead.asReadonly();
  private readonly typedSerial = signal(0);
  /** Counts the author's edits, so a check can notice the text changed after it read. */
  readonly editSerial = this.typedSerial.asReadonly();
  private readonly savedEditSerial = signal(0);
  /** Moves each time the open branch's text is saved: what reads the saved file again follows it. */
  readonly savedSerial = this.savedEditSerial.asReadonly();
  private readonly fileState = signal<SaveState>('saved');
  readonly saveState = this.fileState.asReadonly();
  private readonly onItsWay = signal(false);
  /** The text is being written to its file. */
  readonly saving = this.onItsWay.asReadonly();
  private readonly question = signal<Conflict | null>(null);
  readonly conflict = this.question.asReadonly();
  private readonly marked = signal<string | null>(null);
  /** The open part that took in words of another program, which are marked in its text. */
  readonly markedPart = this.marked.asReadonly();
  private readonly caretAsked = signal(0);
  /** Moves each time the caret is to go into the text. */
  readonly focusSerial = this.caretAsked.asReadonly();
  readonly current = computed(() => {
    const loaded = this.loaded();
    if (!loaded) return null;
    const documents = this.open.work()?.documents;
    const kind = documents?.find((document) => document.id === loaded.view.id)?.kind;
    // A document of the work is named in the interface's words, not by its file; the outline by its kit's or the author's (P19).
    const name = kind ? documentName(documents, kind) : '';
    const named = kind ? { label: name, trail: [name] } : {};
    return { ...loaded.view, ...named, status: this.branchStatus(), planned: loaded.planned(), reopened: loaded.reopened() };
  });
  /**
   * Whether what is open is the notes kept beside an episode's branches: a Markdown file of `branches/` that is neither a part nor
   * a document of the work. It has no state, point of view or check of a part.
   */
  readonly isNote = computed(() => {
    const id = this.loaded()?.view.id;
    const work = this.open.work();
    return id !== undefined && work !== null && !work.nodes.some((node) => node.id === id) && !work.documents.some((document) => document.id === id);
  });
  /** Whether the open part's text is locked: approved, scheduled or published, and not unlocked. */
  readonly locked = computed(() => {
    const loaded = this.loaded();
    const status = this.branchStatus();
    return Boolean(loaded?.view.publishable && status && status !== 'draft' && this.unlockedBranch() !== loaded.view.id);
  });
  /** Whether she can type in the text: what she typed while an operation holds it would go when the operation shows what it wrote. */
  readonly writable = computed(() => !this.frozen() && !this.locked());
  readonly readingMinutes = computed(() => this.loaded()?.readingMinutes() ?? null);
  /** The header image of the open part, when it has one. */
  readonly cover = computed(() => this.loaded()?.cover() ?? null);

  constructor() {
    this.engine.onBranchChangedOutside((change) => void this.text.changedOutside(change)).catch(() => undefined);
  }

  /** `beside` is told from now on what happens to the open text. */
  standBeside(beside: BesideText): void {
    this.beside.push(beside);
  }

  /**
   * Shows a branch in the editor. `how` is true for a change the engine made to the part already in it, where what was typed stays
   * undoable and which may have another place now, and «outside» when another program made it, which marks what is new too.
   */
  show(view: BranchView, how: boolean | 'outside' = false): void {
    const before = this.loaded();
    const same = before !== null && (how !== false || before.view.id === view.id);
    if (same) this.keepBeside(before.view.id, view.id);
    else this.bridge.editor?.paragraph.letGo();
    // Load the prose and its revision together before another action can take an editor snapshot.
    this.text.reread(() => this.putInEditor(view, how, same));
    this.part.set(new Loaded(view, this.open.id() ?? '', same ? before.opening : ++this.openings));
    this.showStatus(view, view.status);
    this.followLock(view);
    this.versionRead.set(null);
    for (const beside of this.beside) beside.shown?.(view, same);
  }

  /** The prose of a branch in the editor: put in place of what it held when the engine only changed the part already there, loaded otherwise. */
  private putInEditor(view: BranchView, how: boolean | 'outside', same: boolean): void {
    const editor = this.bridge.editor;
    if (!editor) return;
    if (!same) this.marked.set(null);
    // A change of level may have it read in lines, or no longer: its blocks are others.
    if (!same || how === false || this.loaded()?.view.level.verse !== view.level.verse) editor.load(view.blocks, view.level.verse);
    else if (how === 'outside') this.marked.set(editor.followOutside(view.blocks) ? view.id : null);
    else editor.refresh(view.blocks);
  }

  /** What is kept under the place of the open text goes with it to its new one. */
  private keepBeside(from: string, to: string): void {
    if (from === to) return;
    if (this.markedPart() === from) this.marked.set(to);
    if (this.unlockedBranch() === from) this.unlockedBranch.set(to);
    this.forms.followText(this.open.id() ?? '', from, to);
  }

  /** No branch stays open: the editor is emptied. */
  letGo(): void {
    this.bridge.editor?.load([]);
    this.clear();
  }

  /** No part stays in front. */
  clear(): void {
    this.part.set(null);
    this.versionRead.set(null);
    for (const beside of this.beside) beside.shown?.(null, false);
  }

  /** The work in front is another one: nothing is left to save or to ask. */
  close(): void {
    this.clear();
    this.text.close();
  }

  /** The open part has another file name: it is the same part, with what she has typed in it, which can be saved again. */
  followMove(moved: ReadonlyMap<string, string>): void {
    const loaded = this.loaded();
    const id = loaded && moved.get(loaded.view.id);
    if (!loaded || !id) return;
    this.keepBeside(loaded.view.id, id);
    this.part.set(loaded.movedTo(id));
    this.text.goOn();
  }

  /** What is typed in a part whose file is gone is let go with it. */
  dropTyped(id: string): void {
    if (this.loaded()?.view.id === id) this.text.letGo();
  }

  /** The open part, when it is this one of this work. */
  loadedBranch(workId: string, branchId: string): Loaded | null {
    const loaded = this.loaded();
    return this.open.id() === workId && loaded?.view.id === branchId ? loaded : null;
  }

  /** The caret goes into the text. */
  focusText(): void {
    this.caretAsked.update((count) => count + 1);
  }

  /** A version of the open part takes the place of the editor, to be read. */
  read(reading: Reading): void {
    this.versionRead.set(reading);
  }

  /** What is known of the version being read has changed. */
  updateReading(change: (reading: Reading | null) => Reading | null): void {
    this.versionRead.update(change);
  }

  /** The editor's text again, to edit. */
  stopReading(): void {
    this.versionRead.set(null);
  }

  /** The author changed the text. */
  edited(): void {
    this.text.edited();
    for (const beside of this.beside) beside.edited?.();
    this.typing.typed(Date.now());
  }

  /** The engine changed the text in the file and the editor shows the same change. */
  rewritten(): void {
    this.text.rewritten();
    this.tellWritten(false);
  }

  /**
   * The engine wrote the open branch outside a save, as a fix does: `revision` is what the file holds
   * now, and the next read of the saved file, as the copy makes, starts from it.
   */
  writtenOutsideSave(branchId: string, revision: string, readingMinutes: number): void {
    const loaded = this.loaded();
    if (loaded?.view.id !== branchId) return;
    loaded.revision = revision;
    loaded.readingMinutes.set(readingMinutes);
    this.tellWritten(true);
  }

  /** A root went to another group: what stands beside the text may say its old place. */
  rootMoved(): void {
    for (const beside of this.beside) beside.rootMoved?.();
  }

  private tellWritten(text: boolean): void {
    for (const beside of this.beside) beside.written?.(text);
  }

  /** Waits until no save is on its way, so what the editor holds unsaved is measured against the revision the file has now. */
  savingDone(): Promise<void> {
    return this.text.idle();
  }

  /** Saves what is unsaved. False when something is left that must not be lost by leaving. */
  async settle(): Promise<boolean> {
    if (this.publishing) return false;
    return await this.text.settle() && await this.roots.flush() && (await this.bridge.settleDraft?.() ?? true);
  }

  /** Saves what is unsaved before a check reads the branch, as a pause would. False when a conflict waits. */
  async flushPending(): Promise<boolean> {
    // Another part may be opening: what she asked for meanwhile is done after it, not dropped.
    if (this.editorBusy() && !await this.untilEditorFree()) return false;
    return this.settle();
  }

  /**
   * Runs `action` with the text at rest, one at a time. It is frozen and saved first; with «keepTyping» autosave only waits while
   * the engine changes the open branch and the editor follows it, typing goes on, so no key is dropped, and whatever is typed
   * meanwhile is saved over the change, never lost. An outside change is replayed afterwards. False when `action` was not run:
   * another operation holds the editor, or something she wrote could not be saved first.
   */
  async settled(action: () => Promise<void>, mode: 'freeze' | 'keepTyping' = 'freeze'): Promise<boolean> {
    if (this.occupied() || this.open.held()) return false;
    this.changingEditor.set(true);
    const letGoOfWork = this.open.hold();
    const keepTyping = mode === 'keepTyping';
    const release = keepTyping ? () => this.text.release() : this.freezeEditor();
    const ready = keepTyping ? this.text.hold() : this.settle();
    const pending = ready.then(async (settled) => {
      if (settled) await action();
      return settled;
    });
    this.editorTransition = pending;
    try {
      return await pending;
    } finally {
      this.editorTransition = null;
      this.changingEditor.set(false);
      letGoOfWork();
      release();
      this.text.replay();
    }
  }

  /** Whether the part is being published. */
  isPublishing(): boolean {
    return this.publishing;
  }

  /** Whether an operation holds the editor, or the part is being published. */
  occupied(): boolean {
    return this.editorBusy() || this.publishing;
  }

  /** Whether no operation holds the editor right now. */
  editorFree(): boolean {
    return !this.occupied() && !this.open.held();
  }

  /** Waits (at most a few seconds) until no other operation holds the editor: a request made meanwhile is carried out, not dropped. */
  async untilEditorFree(): Promise<boolean> {
    for (let waited = 0; waited < 5000 && !this.editorFree(); waited += 50) await new Promise((resolve) => setTimeout(resolve, 50));
    return this.editorFree();
  }

  /** Resolves once the operation that holds the text, if one does, has ended. */
  async transitionDone(): Promise<void> {
    await this.editorTransition?.catch(() => undefined);
  }

  private freezeEditor(): () => void {
    const editor = this.bridge.editor;
    // Turning the text read-only takes the caret out of it: it goes back where it was when the text opens again.
    const focused = editor?.hasFocus() ?? false;
    this.frozen.set(true);
    this.followWritable();
    return () => {
      this.frozen.set(false);
      if (this.bridge.editor !== editor) return;
      this.followWritable();
      if (focused && this.writable()) editor?.focusCaret();
    };
  }

  private followWritable(): void {
    this.bridge.editor?.setEditable(this.writable());
  }

  /**
   * Writes something other than the text on the saved revision of the open part, and takes the revision the engine answers with
   * what `take` says of it. Typing goes on meanwhile, and the next autosave starts from that revision. A file another program
   * changed is shown, or asked about; anything else the engine refuses is handed over.
   */
  async writeOnSaved<Receipt extends { revision: string }>(
    write: (workId: string, loaded: Loaded) => Promise<Receipt>,
    take: (receipt: Receipt, loaded: Loaded) => void = () => undefined,
  ): Promise<Written> {
    const work = this.open.work();
    const loaded = this.loaded();
    if (!work || !loaded || this.reading()) return 'failed';
    let result = 'failed' as Written;
    await this.settled(async () => {
      try {
        const receipt = await write(work.id, loaded);
        loaded.revision = receipt.revision;
        take(receipt, loaded);
        result = 'done';
        this.tellWritten(false);
      } catch (error) {
        if (error instanceof EngineError) result = error.code === 'externalEditConflict' ? 'outside' : error;
      }
    }, 'keepTyping');
    if (result === 'outside') await this.foundChanged(work.id, loaded.view.id);
    return result;
  }

  /** Sets who tells the open branch (a character root) or clears it. False when nothing was written. */
  async setPointOfView(root: string | null): Promise<boolean> {
    return await this.writeOnSaved((workId, loaded) => this.engine.setBranchPointOfView(workId, loaded.view.id, root, loaded.revision)) === 'done';
  }

  /** A write of the part was refused because another program had changed its file: it is shown, or asked about. */
  async foundChanged(workId: string, branchId: string): Promise<void> {
    if (this.loadedBranch(workId, branchId)) await this.text.foundChanged();
  }

  /** A check may read an outside edit before the watcher. Show that revision before marking its slips. */
  async showCheckedRevision(workId: string, checked: Loaded, revision: string): Promise<Loaded | null> {
    const work = this.open.work();
    if (work?.id !== workId) return null;
    if (this.loaded() === checked && checked.revision !== revision && !this.text.unsaved) await this.text.readAgain();
    const loaded = this.loaded();
    return this.open.work() === work && loaded?.view.id === checked.view.id && loaded.revision === revision ? loaded : null;
  }

  /** Reads the open text again after something else wrote its file, unless she has words of her own in it. */
  async readOpenText(id: string): Promise<void> {
    if (this.loaded()?.view.id === id) await this.text.readAgain();
  }

  /** The author chose the other program's version of the open part. */
  followOutside(): Promise<void> {
    return this.text.followOutside();
  }

  /** The author chose their own version of the open part. */
  keepMine(): Promise<void> {
    return this.text.keepMine();
  }

  showDifferences(shown: boolean): void {
    this.text.showDifferences(shown);
  }

  /** Asks which of the two versions to keep. Nothing is saved until she says. */
  askWhichToKeep(): void {
    this.text.askWhichToKeep();
  }

  /** Whether nothing is saved until she says which of the two versions to keep. */
  waitsForHer(): boolean {
    return this.text.waitsForHer;
  }

  /** Whether she was asked about the two versions of a part that another program changed at `changedAt`. */
  wasAskedAbout(id: string, changedAt: number): boolean {
    return this.text.wasAskedAbout(id, changedAt);
  }

  /** The author unlocks the open part's approved or published text; the engine writes it down first. */
  async unlock(): Promise<boolean> {
    const work = this.open.work();
    const loaded = this.loaded();
    if (!work || !loaded || !this.locked()) return false;
    try {
      await this.engine.unlockBranch(work.id, loaded.view.id);
    } catch {
      return false;
    }
    this.unlockedBranch.set(loaded.view.id);
    this.followWritable();
    return true;
  }

  /** The author gave the open part a state: its text is locked or not as the engine says, which keeps open one she had unlocked. */
  statusChosen(view: BranchView, status: BranchStatus, locked: boolean): void {
    this.unlockedBranch.set(status !== 'draft' && !locked ? view.id : null);
    this.showStatus(view, status);
    this.followWritable();
  }

  private showStatus(view: BranchView, status: BranchStatus | null): void {
    this.branchStatus.set(status);
    if (view.publishable && status) this.open.showStatus(view, status);
  }

  /** The part just shown is locked or not as the engine says, and the editor follows. */
  private followLock(view: BranchView): void {
    this.unlockedBranch.set(view.publishable && view.status && view.status !== 'draft' && !view.locked ? view.id : null);
    this.followWritable();
  }

  /** Keep pending typing available for the confirmation while the publish dialog is open. */
  holdForPublish(): void {
    void this.text.hold();
  }

  releasePublish(): void {
    this.text.release();
  }

  /**
   * Runs the publication of the open part: meanwhile nothing else takes the editor and autosave waits. «outside» when it was refused
   * because another program had changed the file.
   */
  async whilePublishing<Done>(workId: string, branchId: string, publish: () => Promise<Done>): Promise<Done | 'outside' | 'failed'> {
    if (this.occupied()) return 'failed';
    this.publishing = true;
    try {
      await this.text.hold();
      return await publish();
    } catch (error) {
      if (!(error instanceof EngineError) || error.code !== 'externalEditConflict') return 'failed';
      this.publishing = false;
      await this.foundChanged(workId, branchId);
      return 'outside';
    } finally {
      this.publishing = false;
      this.text.replay();
    }
  }

  /** What a publication takes with it: the words that are not saved yet, null when they all are. */
  pendingText(): PendingText | null {
    return this.text.pending();
  }

  /** The words that waited went to the file with the publication. */
  textTaken(pending: PendingText): void {
    this.text.taken(pending);
  }

  /** How many edits of their own the author has made in the editor. */
  typedEdits(): number {
    return this.bridge.editor?.typedCount() ?? 0;
  }

  /** How many steps the editor can undo: what was typed in the part shown. */
  undoDepth(): number {
    return this.bridge.editor?.undoDepth() ?? 0;
  }

  paragraphNumber(blockId: string): number | null {
    this.editSerial();
    return this.bridge.editor?.paragraphNumber(blockId) ?? null;
  }

  metricsDraft(): MetricsDraft | null {
    const loaded = this.loaded();
    const editor = this.bridge.editor;
    if (!loaded || !editor || this.roots.active() || this.editSerial() === this.savedEditSerial()) return null;
    return { branchId: loaded.view.id, base: loaded.revision, edits: editor.edits() };
  }

  /** What the text of the open part asks of the app and of the engine. */
  private partPorts(): PartPorts<Loaded> {
    return {
      part: () => this.loaded(),
      editor: () => this.bridge.editor,
      onScreen: () => !this.roots.active(),
      busy: () => this.occupied(),
      keepsVersions: () => this.open.keepsVersions(),
      save: (loaded, edits, base, keepMine) => this.saveOver(loaded, edits, base, keepMine),
      read: ({ workId, view }) => this.engine.openBranch(workId, view.id).catch(() => null),
      peek: ({ workId, view }) => this.engine.peekBranch(workId, view.id).catch((error: unknown) =>
        (error instanceof EngineError && error.code === 'notFound' ? 'gone' as const : null)),
      keep: ({ workId, view }, edits) => void this.engine.keepUnsavedText(workId, view.id, edits).catch(() => undefined),
      show: (view, outside) => this.show(view, outside ? 'outside' : false),
      changed: () => this.followText(),
      now: () => Date.now(),
    };
  }

  /** The signals of the screen say what is known of the text. */
  private followText(): void {
    this.typedSerial.set(this.text.typed);
    this.savedEditSerial.set(this.text.saved);
    this.fileState.set(this.text.state);
    this.onItsWay.set(this.text.saving);
    this.question.set(this.text.conflict);
  }

  private async saveOver(loaded: Loaded, edits: BlockEdit[], base: string, keepMine: boolean): Promise<Saved> {
    const editor = this.bridge.editor;
    if (!editor) return { result: 'failed' };
    try {
      const receipt = await this.engine.saveBranch(loaded.workId, loaded.view.id, edits, { base, keepMine, review: editor.proposals.review() });
      loaded.readingMinutes.set(receipt.readingMinutes);
      this.followApproval(loaded, receipt.status);
      // The file changed just now: "Ahora" says when.
      this.tellWritten(false);
      return { result: 'saved', revision: receipt.revision };
    } catch (error) {
      return { result: error instanceof EngineError && error.code === 'externalEditConflict' ? 'conflict' : 'failed' };
    }
  }

  /** An approved part whose text changed is a draft again, and approved once more when its text is put back: it says so at once. */
  private followApproval(loaded: Loaded, status: BranchStatus | null): void {
    if (status === null) return;
    loaded.reopened.set(status === 'draft');
    this.showStatus(loaded.view, status);
  }
}
