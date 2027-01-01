// Saving the part as the desktop does: two seconds after the last edit, one save at a time, and at once when something is about to
// leave the part. The timing and the scheduling are the desktop's (`ui/src/rules/writing/autosave.ts`), shared as they are; the save itself
// is the engine's, through the bridge: it composes the Markdown and writes it through its store over the revision that was read.
import { AUTOSAVE_MS, SaveScheduler, type SaveResult, type Timers } from '@ui/rules/writing/autosave';

import type { BlockEdit } from '../../platform/blocks';
import type { SaveState } from '../../space/part';

/** What a save came to, as the bridge says it. */
export type Saved =
  | { readonly result: 'saved'; readonly revision: string; readonly readingMinutes: number }
  /** The file changed on disk since it was read: nothing was written. */
  | { readonly result: 'conflict' }
  /** The part is locked: nothing was written. */
  | { readonly result: 'locked' }
  | { readonly result: 'failed'; readonly detail: string };

/** How long until a save the folder did not take is tried again. */
export const AGAIN_MS = 5000;

/** What the saver needs from the screen and the engine. */
export interface SaverPorts {
  /** The blocks as the editor holds them now, as the engine's edits. */
  edits(): Promise<BlockEdit[]>;
  /** Saves these edits over the revision that was read; `keepMine` is the author's choice of her text over the one on disk. */
  save(edits: BlockEdit[], revision: string, keepMine: boolean): Saved;
  /** The engine saved these edits: the editor now knows the blocks they name. */
  acknowledge(edits: BlockEdit[]): void;
  /** Something the screen shows changed. */
  changed(): void;
}

export class PartSaver {
  private readonly scheduler: SaveScheduler;
  private revisionRead: string;
  private serial = 0;
  private savedSerial = 0;
  private outsideChange = false;
  private minutes: number | null = null;
  private choseMine = false;
  private writing = false;
  private refused: 'failed' | 'locked' | null = null;
  private again: unknown = null;

  constructor(
    private readonly ports: SaverPorts,
    revision: string,
    private readonly timers: Timers,
    delay: number = AUTOSAVE_MS,
  ) {
    this.revisionRead = revision;
    this.scheduler = new SaveScheduler(() => this.run(), timers, delay);
  }

  /** «Guardado» while the file holds what the editor holds; «Sin guardar» from the first edit until a save says so. */
  get state(): SaveState {
    return this.serial === this.savedSerial ? 'saved' : 'unsaved';
  }

  /** A save is under way: it began and has not said how it ended. */
  get saving(): boolean {
    return this.writing;
  }

  /** The file changed on disk since it was read: nothing more is saved until the author chooses. */
  get changedOutside(): boolean {
    return this.outsideChange;
  }

  /** Why the last save wrote nothing: the folder did not take it, which is tried again by itself, or the part is locked, which is hers to open. */
  get refusal(): 'failed' | 'locked' | null {
    return this.refused;
  }

  /** How long the text takes to read as it was last written, when it was. */
  get readingMinutes(): number | null {
    return this.minutes;
  }

  get revision(): string {
    return this.revisionRead;
  }

  /** The author edited the text. */
  edited(): void {
    this.serial += 1;
    this.scheduler.edited();
    this.ports.changed();
  }

  /** Saves what is unsaved now (the part is about to go away or the app to the background). */
  async flush(): Promise<void> {
    await this.scheduler.flush();
  }

  /** The screen holds this part no more: nothing else is tried. */
  stop(): void {
    this.scheduler.pause();
  }

  /** The part was read again from the file: it is what the editor shows, and nothing waits to be saved. */
  reread(revision: string): void {
    this.revisionRead = revision;
    this.savedSerial = this.serial;
    this.choseMine = false;
    this.outsideChange = false;
    this.refuse(null);
    this.scheduler.reset();
    this.ports.changed();
  }

  /**
   * The engine wrote the part outside a save (she accepted a proposal, a fix of the check, marking it published) and the editor holds
   * the very same text: the next save is made over what the file holds now, and nothing waits to be saved.
   */
  written(revision: string, readingMinutes: number | null = null): void {
    this.revisionRead = revision;
    this.minutes = readingMinutes ?? this.minutes;
    this.ports.changed();
  }

  /** The author chose to keep her own text over the other program's: the next save is made over that file's revision. */
  keepMine(theirs: string): void {
    this.revisionRead = theirs;
    this.choseMine = true;
    this.outsideChange = false;
    this.scheduler.reset();
    this.scheduler.edited();
    this.ports.changed();
  }

  private async run(): Promise<SaveResult> {
    this.writing = true;
    this.ports.changed();
    const result = await this.write().catch((): Saved['result'] => 'failed');
    this.writing = false;
    this.refuse(result === 'failed' || result === 'locked' ? result : null);
    this.ports.changed();
    return result === 'locked' ? 'failed' : result;
  }

  /** Hands over the text the page holds, and takes in what the engine says of it. */
  private async write(): Promise<Saved['result']> {
    const serial = this.serial;
    const edits = await this.ports.edits();
    const saved = this.ports.save(edits, this.revisionRead, this.choseMine);
    if (saved.result === 'conflict') this.outsideChange = true;
    if (saved.result === 'saved') {
      this.revisionRead = saved.revision;
      this.choseMine = false;
      this.savedSerial = serial;
      this.minutes = saved.readingMinutes;
      this.ports.acknowledge(edits);
    }
    return saved.result;
  }

  private refuse(why: 'failed' | 'locked' | null): void {
    this.refused = why;
    this.timers.clear(this.again);
    this.again = why === 'failed' ? this.timers.set(() => void this.flush(), AGAIN_MS) : null;
  }
}
