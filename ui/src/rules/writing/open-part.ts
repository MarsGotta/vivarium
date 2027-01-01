// Plain TypeScript, no framework: the text of the open part and the file it comes from. Up to which of her edits the file holds, over
// which bytes the next save goes, and what to do when another program changes the file: its text is taken in when no word of hers is in
// the way, her paragraph is put in it when it has one sure place there, and otherwise she is asked which of the two to keep, once she
// has stopped writing.
import type { Block, BlockEdit, BranchView } from '../../engine/bindings';
import { type SaveResult, SaveScheduler, type Timers } from './autosave';
import { type HeldChange, OutsideQueue } from './outside-queue';

export type SaveState = 'saved' | 'unsaved';

/** The author's text and the file disagree: another program changed the file. */
export interface Conflict {
  /** When the other program last changed the file, in seconds since 1970. */
  modifiedAt: number;
  /** The other program's version the question presents: the file as it was when the question last read it; null when it could not be read. */
  theirs: BranchView | null;
  /** Whether the question shows what differs between the two versions: it does when it opens, and again when the file changes. */
  differences: boolean;
}

/** The part in the editor: another object each time it is read. */
export interface HeldPart {
  readonly workId: string;
  readonly view: { readonly id: string };
  /** A token for the bytes the file held when the text was last read or saved. */
  revision: string;
}

/** What is asked of the editor that shows the part. */
export interface PartEditor {
  edits(): BlockEdit[];
  /** The file holds these edits. */
  acknowledge(edits: BlockEdit[]): void;
  /** The paragraph that may be open where its Vista draws it. */
  readonly paragraph: {
    /** Whether she has written in it. */
    written(): boolean;
    /** Whether it is all she has unsaved, with one sure place among `blocks`. */
    fits(blocks: readonly Block[]): boolean;
    letGo(): void;
  };
}

/** What a save came to. */
export type Saved = { readonly result: 'saved'; readonly revision: string } | { readonly result: 'conflict' | 'failed' };

/** What the text needs from the app and the engine. */
export interface PartPorts<Part extends HeldPart> {
  part(): Part | null;
  editor(): PartEditor | null;
  /** Whether the part is what the centre shows: under a root it is not, and it is read again when it comes back. */
  onScreen(): boolean;
  /** Whether an operation holds the editor, which shows the part before it, or none, or the part is being published. */
  busy(): boolean;
  keepsVersions(): boolean;
  /** Writes the text over the bytes `base`, which are the other program's when she chose to keep hers. */
  save(part: Part, edits: BlockEdit[], base: string, keepMine: boolean): Promise<Saved>;
  /** Reads the file to show it: the next save goes over what it holds. Null when it cannot be read. */
  read(part: Part): Promise<BranchView | null>;
  /** Reads what the file holds and nothing else; null when it cannot be read. */
  peek(part: Part): Promise<BranchView | 'gone' | null>;
  /** Puts what she typed in a version, without writing it. */
  keep(part: Part, edits: BlockEdit[]): void;
  /** Shows a text read from the file, with what is new marked when another program wrote it. */
  show(view: BranchView, outside: boolean): void;
  /** Something the screen says of the text changed. */
  changed(): void;
  /** The time, in milliseconds since 1970. */
  now(): number;
}

/** The text a publication takes with it, up to the edit it was read at. */
export interface PendingText {
  readonly edits: BlockEdit[];
  readonly stamp: number;
}

export class OpenPart<Part extends HeldPart> {
  /** Her edits, counted, and the last of them the file holds. */
  typed = 0;
  saved = 0;
  state: SaveState = 'saved';
  /** The text is being written to its file. */
  saving = false;
  conflict: Conflict | null = null;
  private readonly ports: PartPorts<Part>;
  private readonly scheduler: SaveScheduler;
  private readonly deferred = new OutsideQueue();
  /** The part whose two versions she was asked about, and when: the notice of outside changes does not tell that change again. */
  private asked: { readonly id: string; readonly at: number } | null = null;
  /** The edit count whose text was last put in a version for the question about which to keep. */
  private keptTyping = -1;
  /** Of the times the file is looked at, for its text to be shown or asked about, only the last one counts. */
  private looks = 0;
  /** The text being read from the file. The engine saves the part it read last: another is not opened before this one has come. */
  private reading: Promise<BranchView | null> = Promise.resolve(null);
  /** She has answered the question, and what she chose is being done. */
  private answering = false;

  constructor(ports: PartPorts<Part>, timers: Timers) {
    this.ports = ports;
    this.scheduler = new SaveScheduler(() => this.save(), timers);
  }

  /** Whether she has text the file does not hold yet, or a save is on its way. */
  get unsaved(): boolean {
    return this.scheduler.unsaved;
  }

  /** Whether nothing is saved until she says which of the two versions to keep. */
  get waitsForHer(): boolean {
    return this.scheduler.waitingForConflict;
  }

  /** The author changed the text. */
  edited(): void {
    this.typed += 1;
    this.scheduler.edited();
    this.ports.changed();
  }

  /** Waits until no save is on its way. */
  async idle(): Promise<void> {
    await this.scheduler.idle();
  }

  /** Saves what is unsaved. False when something is left that must not be lost by leaving. */
  async settle(): Promise<boolean> {
    await this.scheduler.flush();
    const settled = !this.scheduler.unsaved && this.conflict === null;
    await this.reading;
    return settled;
  }

  /** Autosave waits until `release` while something else writes the file, once the save on its way ends. False when that one was not made. */
  async hold(): Promise<boolean> {
    const saved = await this.scheduler.hold();
    return saved === 'saved' && !this.scheduler.waitingForConflict && this.conflict === null;
  }

  release(): void {
    this.scheduler.release();
  }

  /** No part is open: nothing is left to save or to ask. */
  close(): void {
    this.scheduler.reset();
    this.conflict = null;
    this.state = 'saved';
    this.ports.changed();
  }

  /** What is typed in a part whose file is gone is let go with it. */
  letGo(): void {
    this.scheduler.reset();
  }

  /** `put` shows a text just read from its file: it is all saved, but for what putting it there writes. */
  reread(put: () => void): void {
    this.scheduler.reset();
    this.lookAgain();
    this.state = 'saved';
    // Read before the text is: a paragraph written in its Vista puts its words back in it, which is an edit to save.
    const stamp = this.typed;
    put();
    this.saved = stamp;
    this.ports.changed();
  }

  /** The engine changed the text in the file and the editor shows the same change. */
  rewritten(): void {
    this.typed += 1;
    this.saved = this.typed;
    this.ports.changed();
  }

  /** What a publication takes with it: the words that are not saved yet, null when they all are. */
  pending(): PendingText | null {
    const editor = this.ports.editor();
    return editor && this.scheduler.unsaved ? { edits: editor.edits(), stamp: this.typed } : null;
  }

  /** The words that waited went to the file with the mark: the text is saved up to the edit they were taken at. */
  taken({ edits, stamp }: PendingText): void {
    this.ports.editor()?.acknowledge(edits);
    this.saved = stamp;
    this.state = 'saved';
    this.leaveTheRest();
    this.ports.changed();
  }

  /** The other program's change is no longer in the way: she is not asked about it, and what she has typed is saved. */
  goOn(): void {
    if (this.scheduler.unsaved && !this.conflict) this.tryHers();
  }

  /** Another program changed the file of a part. */
  async changedOutside(change: HeldChange): Promise<void> {
    // While a part is being opened the editor still shows the one before it, or none: the change is looked at once the editor is free,
    // and once what she chose of the change before it is done.
    if (this.ports.busy() || this.answering) return this.deferred.hold(change);
    if (!this.ports.onScreen()) return;
    const part = this.ports.part();
    if (!part || change.workId !== part.workId || change.branchId !== part.view.id) return;
    // With the question open, or on its way, and the file changed again, the question presents the newer version.
    if (this.scheduler.waitingForConflict) return this.present(change.modifiedAt);
    if (!this.wroteElsewhere()) return this.takeIn(part, change.modifiedAt);
    // Her words go first: the file is looked at once it has them, unless it refuses them.
    this.deferred.hold(change);
    this.tryHers();
  }

  /** Looks at what changed outside while the editor was held, or while she had words to save. */
  replay(): void {
    for (const change of this.deferred.take()) void this.changedOutside(change);
  }

  /** Another write of the part found that another program had changed its file: nothing was written. */
  async foundChanged(): Promise<void> {
    const part = this.ports.part();
    if (!part) return;
    if (!this.wroteElsewhere()) await this.takeIn(part);
    // Words of hers that are still in the way are asked about at once: the dialog of a publication may be holding the saves.
    await this.scheduler.flush();
  }

  /** Reads the text again after something else wrote its file, unless she has words of her own in it. */
  async readAgain(): Promise<void> {
    const part = this.ports.part();
    if (part) await this.takeIn(part);
  }

  /** The author chose the other program's version: the editor shows it and the text the author typed is let go. */
  followOutside(): Promise<void> {
    return this.answer(async (part, editor) => {
      const fresh = await this.ports.read(part);
      if (this.ports.part() !== part) return;
      if (!fresh) return this.present();
      this.conflict = null;
      editor.paragraph.letGo();
      this.ports.show(fresh, false);
    });
  }

  /**
   * The author chose their own version: it is written over the other program's version that the
   * question presents, and over no other. If the file holds anything else by then, nothing is written
   * and the question presents what it holds now, with the differences open.
   */
  keepMine(): Promise<void> {
    return this.answer(async (part, editor) => {
      const theirs = this.conflict?.theirs;
      // Nothing was presented to choose against: present it, and the author chooses again.
      if (!theirs) return this.present();
      const result = await this.write(part, editor, theirs.revision, true);
      if (result === 'conflict') return this.present();
      if (result === 'failed') return;
      this.conflict = null;
      this.leaveTheRest();
      this.ports.changed();
    });
  }

  /** Does what she chose, once: another press meanwhile is the same answer. */
  private async answer(choice: (part: Part, editor: PartEditor) => Promise<void>): Promise<void> {
    const part = this.ports.part();
    const editor = this.ports.editor();
    if (!part || !editor || this.answering) return;
    this.answering = true;
    try {
      await choice(part, editor);
    } finally {
      this.answering = false;
      this.replay();
    }
  }

  /** The author asked to see, or to stop seeing, what differs between the two versions. */
  showDifferences(shown: boolean): void {
    if (this.conflict) this.conflict = { ...this.conflict, differences: shown };
    this.ports.changed();
  }

  /** Asks which of the two versions to keep. Nothing is saved until she says. */
  askWhichToKeep(modifiedAt = this.seconds()): void {
    this.scheduler.pause();
    const id = this.ports.part()?.view.id;
    this.asked = id === undefined ? null : { id, at: this.seconds() };
    void this.present(modifiedAt);
  }

  /** Whether she was asked about the two versions of a part that another program changed at `changedAt`, which is said once. */
  wasAskedAbout(id: string, changedAt: number): boolean {
    const asked = this.asked?.id === id && changedAt <= this.asked.at;
    if (asked) this.asked = null;
    return asked;
  }

  private async save(): Promise<SaveResult> {
    const part = this.ports.part();
    const editor = this.ports.editor();
    if (!part || !editor) return 'saved';
    this.saving = true;
    this.ports.changed();
    const stamp = this.typed;
    const result = await this.write(part, editor, part.revision, false);
    this.saving = false;
    this.ports.changed();
    if (result === 'saved') void this.idle().then(() => this.replay());
    if (result !== 'conflict') return result;
    // The words went with their paragraph into the text as the file holds it now: they are an edit of it, still to be saved.
    if (await this.followParagraph(part)) return 'saved';
    if (this.typed === stamp) {
      this.askWhichToKeep();
      return 'conflict';
    }
    // The question never takes the caret from her: she has begun to write again, and the next save asks it.
    this.tryHers();
    return 'failed';
  }

  /** Writes the text as the editor holds it now over the bytes `base`. */
  private async write(part: Part, editor: PartEditor, base: string, keepMine: boolean): Promise<SaveResult> {
    const edits = editor.edits();
    const stamp = this.typed;
    const saved = await this.ports.save(part, edits, base, keepMine);
    if (saved.result === 'saved') {
      part.revision = saved.revision;
      editor.acknowledge(edits);
      this.saved = stamp;
      this.state = 'saved';
    } else if (saved.result === 'failed') {
      this.state = 'unsaved';
    }
    this.ports.changed();
    return saved.result;
  }

  /** The file holds her text up to `saved`: only what was written in it since is still to be saved. */
  private leaveTheRest(): void {
    this.scheduler.reset();
    if (this.typed !== this.saved) this.scheduler.edited();
  }

  /** Whether the editor has words to save that are not only those of a paragraph open where its Vista draws it. */
  private wroteElsewhere(): boolean {
    return this.scheduler.unsaved && !this.writingParagraph();
  }

  /** Whether the author has written in a paragraph that is open where its Vista draws it. */
  private writingParagraph(): boolean {
    return this.ports.editor()?.paragraph.written() ?? false;
  }

  /**
   * The file changed while the author writes a paragraph where its Vista draws it. When that paragraph is all she has unsaved and it
   * has one sure place in the file as it is now, the editor shows the file and her words go to that place. False when it is not sure:
   * the editor keeps what it had, and she has to be asked.
   */
  private async followParagraph(part: Part): Promise<boolean> {
    const editor = this.ports.editor();
    if (!editor || !this.writingParagraph()) return false;
    const theirs = await this.ports.peek(part);
    if (this.ports.part() !== part) return true;
    if (!theirs || theirs === 'gone' || !editor.paragraph.fits(theirs.blocks)) return false;
    const fresh = await this.ports.read(part);
    if (this.ports.part() !== part) return true;
    if (!fresh || !editor.paragraph.fits(fresh.blocks)) return false;
    this.ports.show(fresh, false);
    return true;
  }

  /** Reads the file and shows it, or asks when words of hers would go. */
  private async takeIn(part: Part, modifiedAt = this.seconds()): Promise<void> {
    // The words of the paragraph she writes may be on their way to the file, and find there that it changed.
    await this.scheduler.idle();
    if (this.ports.part() !== part || this.conflict) return;
    // Reading a part makes it the one the engine saves: under an operation that would be another by the time it ends.
    if (this.ports.busy()) return this.lookLater(part, modifiedAt);
    const revision = part.revision;
    const look = this.lookAgain();
    this.reading = this.ports.read(part);
    const fresh = await this.reading;
    if (look !== this.looks || this.ports.part() !== part || part.revision !== revision) return;
    if (fresh) this.showOutside(part, fresh, modifiedAt);
    else if (this.scheduler.waitingForConflict) this.askWhichToKeep(modifiedAt);
  }

  private showOutside(part: Part, fresh: BranchView, modifiedAt: number): void {
    if (this.ports.busy()) return this.lookLater(part, modifiedAt);
    if (part.revision === fresh.revision) return this.sameText();
    const writing = this.writingParagraph();
    const hers = (this.scheduler.unsaved || writing) && !this.ports.editor()?.paragraph.fits(fresh.blocks);
    // What another program left goes in the open text, with the caret where it was and the new words marked.
    if (!hers) this.ports.show(fresh, !writing);
    else if (this.scheduler.unsaved) this.tryHers();
    // She has nothing to save, but the other program took out a paragraph of hers that was saved.
    else this.askWhichToKeep(modifiedAt);
  }

  /** The file holds what the text came from: there are no two versions, and what she has written since is saved as ever. */
  private sameText(): void {
    if (!this.scheduler.unsaved) this.state = 'saved';
    this.tryHers();
    this.ports.changed();
  }

  private lookLater(part: Part, modifiedAt: number): void {
    this.deferred.hold({ workId: part.workId, branchId: part.view.id, modifiedAt });
  }

  /**
   * Her words go to the file once she stops writing, as ever. It takes them when it holds what they came from, for what was told may be
   * in her text already; when it does not, the save is refused and she is asked.
   */
  private tryHers(): void {
    this.lookAgain();
    this.scheduler.resume();
  }

  private lookAgain(): number {
    this.looks += 1;
    return this.looks;
  }

  /**
   * Reads the other program's version as the file holds it now and puts it in the question, which
   * opens only once there is something to present, and opens showing both versions. A version that
   * differs from the one the question presented is shown at once, with the differences open, so that
   * no choice is made against a version the author has not been shown.
   */
  private async present(modifiedAt?: number): Promise<void> {
    const part = this.ports.part();
    if (!part) return;
    const look = this.lookAgain();
    const theirs = await this.ports.peek(part);
    if (look !== this.looks || this.ports.part()?.view.id !== part.view.id) return;
    // The change was taken back before she was asked: there are no two versions, and with the file read again her words go over it.
    if (!this.conflict && theirs !== 'gone' && theirs?.revision === part.revision) {
      this.tryHers();
      return this.takeIn(part, modifiedAt);
    }
    this.keepTypedText(part);
    // There is no other version to choose: the file is not there, and the notice says so. Her words stay in the editor.
    if (theirs === 'gone') {
      this.conflict = null;
      this.state = 'unsaved';
    } else {
      this.conflict = this.questionAbout(theirs, modifiedAt);
    }
    this.ports.changed();
  }

  /**
   * Both texts survive whichever the author picks: the other program's bytes were put in a version when the file
   * changed, and what the author typed and has not saved goes into one now, once for each text, without being written.
   */
  private keepTypedText(part: Part): void {
    const editor = this.ports.editor();
    // A paragraph being written in its Vista may be saved already: the other program's file has it no more.
    const typed = this.typed !== this.saved || this.writingParagraph();
    if (!editor || !typed || this.keptTyping === this.typed) return;
    this.keptTyping = this.typed;
    this.ports.keep(part, editor.edits());
  }

  /** The question as it stands once the other program's version is `theirs`. */
  private questionAbout(theirs: BranchView | null, modifiedAt: number | undefined): Conflict {
    const before = this.conflict;
    const times = [theirs?.modifiedAt, modifiedAt, before?.modifiedAt];
    return {
      modifiedAt: times.find((time) => time !== undefined) ?? this.seconds(),
      theirs,
      // The question opens with its two versions folded, for both are kept. Without versions the choice is for good, and one that
      // is not the one she was shown is news: then they are shown at once.
      differences: !this.ports.keepsVersions() || (before !== null && (before.differences || before.theirs?.revision !== theirs?.revision)),
    };
  }

  private seconds(): number {
    return Math.floor(this.ports.now() / 1000);
  }
}
