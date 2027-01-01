// The part the editor holds: opened through the engine, saved as she writes (two seconds after the last edit), and looked at again
// when its file is written behind the editor. What the file does not take is held on the device, and given back when the page or the
// app was closed with it. The writing screen says when each thing happens, and draws what is kept here.
import type { Space } from 'vivarium-bridge';
import { WINDOW_TIMERS } from '@ui/rules/writing/autosave';
import { blockKey, blockOfEdit } from '@ui/rules/writing/blocks';

import type { EditorHandle, Held, Shown } from '../../editor/EditorView';
import { dropWords, heldWords, holdWords, moveWords, type HeldWords, type WordsPlace } from '../../space/held-words';
import { savedFrom } from './part-bridge';
import { outcomeOfCall } from '../../space/reviewed';
import { notifySaved } from '../../space/sync-events';
import type { Block, BlockEdit } from '../../platform/blocks';
import { GUIDE_ID } from '../documents/docs';
import { parsePart } from './part';
import { type Part } from '../../space/part';
import { PartSaver, type Saved } from './saver';

type Bridge = Pick<ReturnType<typeof Space.open>, 'openPart' | 'openPlace' | 'partStamp' | 'savePart' | 'recoverPart' | 'keepUnsavedText' | 'recordVersion' | 'linkedSpace'>;

/** How long her words may be nowhere but in memory, while she writes on and no save has had its turn. */
const HOLD_MS = 5000;

export type Place = { readonly work: string; readonly part: string };

/** What the screen is for: `title` is what a document of the work is called, which the engine names by its file. */
export type Asked = Place & { readonly title?: string | undefined };

/** What became of the file her unsaved words are for: it says something else since then, or it is not there. `kept` is whether hers are
 * in a version, as the others are. */
export type Theirs = { readonly revision: string; readonly modifiedAt: number; readonly kept: boolean } | 'gone';

/** A part read from its file, and its text for the page: both as they were read, whatever the route or the tree say since. */
interface Opened {
  readonly part: Part;
  readonly shown: Shown;
}

/** What the session has of the screen. */
export interface Desk {
  /** The page her text is in. */
  page(): EditorHandle | null;
  /** The part the screen is for, which is not the one in the page while the last one is being saved. */
  asked(): Asked;
  /** Takes the screen to this part, with nothing of what was asked of another. */
  go(to: Asked): void;
  /** Something the screen shows changed. */
  changed(): void;
}

const isAt = (one: Place | null, other: Place): boolean => one?.work === other.work && one.part === other.part;

/** A part to write in: with the text of its file or, when the file does not have it yet, with hers. */
function openedAs(key: string, part: Part, { blocks, verse }: Pick<Part, 'blocks' | 'verse'> = part): Opened {
  return { part, shown: { key, blocks, verse, ...(blocks !== part.blocks && { over: part.blocks }) } };
}

const says = (blocks: readonly Block[]): string => JSON.stringify(blocks.map(blockKey));

/** Whose part the engine has open: it has one for the whole app, and that one is still theirs wherever a sync takes it. */
let holder: PartSession | null = null;

/** Where that part was when its session last looked: what waits there on the device is for the session to take along. */
export const editorPlace = (): Place | null => holder?.place.current ?? null;

export class PartSession {
  opened: Opened | { readonly missing: true } | null = null;
  /** What is asked of her when her words and the file part ways: when the other text was written, or that the file is not there. */
  theirs: Theirs | null = null;
  /** What saves the part, and the part the page holds: the reviews and the proofs read them at any moment. */
  readonly saver: { current: PartSaver | null } = { current: null };
  readonly place: { current: Place | null } = { current: null };
  /** How many texts the page was given to write in: each has a key of its own, as a part keeps its text when it goes to another place. */
  private texts = 0;
  /** Which opening is the last one asked for: an earlier one that was still saving the last part goes no further. */
  private turn = 0;
  private review: unknown = null;
  private title: string | undefined;
  /** Her text as the page last said it, while the file does not have it, and since when it is nowhere but here. */
  private words: Block[] | null = null;
  private since = 0;
  /** The last text of hers that went into a version: each goes into one once. */
  private versioned: string | null = null;

  constructor(private readonly space: Bridge, private readonly desk: Desk) {}

  /**
   * Opens the part the screen is for. What she typed in the last one is put away first, while the page still holds it, and only then is
   * the other loaded. If it cannot be, she stays where her text is.
   */
  async open(): Promise<void> {
    const turn = (this.turn += 1);
    const { title, ...asked } = this.desk.asked();
    const old = this.saver.current;
    const held = this.place.current;
    // The part went to another place and the screen after it: the page has her text, and keeps it.
    if (old && isAt(held, asked)) return void this.openAgain();
    const away = await this.leave();
    if (turn !== this.turn) return;
    if (!away && this.place.current) return this.goTo(this.place.current);
    this.title = title;
    this.show(asked);
  }

  /** Puts a part in the page as its file says it, or as she left it when the file never got her words. Without either there is none. */
  private show(asked: Place): void {
    this.saver.current?.stop();
    holder = null;
    const file = this.read(asked);
    const held = this.waiting(asked, file);
    const hers = held && held.as;
    const part = file ?? hers;
    this.place.current = part && asked;
    this.saver.current = part && this.saverFrom((hers ?? part).revision);
    this.opened = part ? openedAs(String((this.texts += 1)), part, hers ?? part) : { missing: true };
    this.words = hers && hers.blocks;
    this.versioned = held?.kept ? says(held.as.blocks) : null;
    this.theirs = null;
    // They are saved as if she typed them now, over the text she wrote them on: a file that says something else is asked about.
    if (hers) this.saver.current?.edited();
    this.desk.changed();
  }

  /** The screen goes away, as it does only with the space she was in: nothing else is opened, tried nor held. */
  close(): void {
    this.turn += 1;
    this.saver.current?.stop();
    this.saver.current = null;
  }

  /**
   * Saves what is unsaved, as she leaves the part. Whether she may: what the file does not take has to be on the device, and between two
   * texts she chooses before she goes.
   */
  readonly leave = async (): Promise<boolean> => {
    const current = this.saver.current;
    await current?.flush();
    if (current?.state !== 'unsaved') return true;
    // What she typed since the save that did not go through is only in the page.
    await this.edits().catch(() => undefined);
    return this.keep() && !(current.changedOutside && this.stamp());
  };

  /** The app leaves the screen, and may be closed before the page has answered a save: her words go to the device first. */
  async putAway(): Promise<void> {
    this.keep();
    await this.leave();
  }

  /** The page says her text after each pause. */
  readonly typed = (held: Held): void => {
    if (this.saver.current?.state !== 'unsaved' || !this.isShown(held)) return;
    this.heard(held);
    if (Date.now() - this.since >= HOLD_MS) this.keep();
  };

  /** iOS took the page away with the text in it: it is given back as she last had it or, when nothing of hers waits, as its file says it. */
  readonly lost = (): void => {
    this.hold();
    const { opened, words } = this;
    if (!words || !opened || !('part' in opened)) return this.seeTheirs();
    const now = this.place.current && this.read(this.place.current);
    this.opened = openedAs(opened.shown.key, now ?? opened.part, { blocks: words, verse: opened.shown.verse });
    this.desk.changed();
  };

  /**
   * Looks at the file: a sync, a view of the work or another screen may have written it. It is read again only when it is not the one she
   * has, or when it was not there.
   */
  async look(): Promise<void> {
    if (this.opened && 'missing' in this.opened) return this.open();
    const current = this.saver.current;
    if (!current) return;
    this.hold();
    const stamp = this.stamp();
    // With no file there to be read her text stays, and a save will say so.
    if (stamp && stamp.revision !== current.revision && !current.changedOutside) await this.reread();
  }

  /** Saves what she typed first, and loads the file only when nothing of hers waits; a save that finds another file leaves her text with the usual question. */
  readonly reread = async (): Promise<void> => {
    const current = this.saver.current;
    if (!current) return;
    await current.flush();
    // Another part by now, or words of hers the file does not hold: the editor keeps what it has.
    if (this.saver.current !== current || current.state === 'unsaved' || current.changedOutside) return;
    this.seeTheirs();
  };

  /** She goes on with the text the file has. What she wrote after she was asked goes into a version first, as the rest did. */
  readonly follow = async (): Promise<void> => {
    const current = this.saver.current;
    const told = this.versioned !== null;
    const edits = await this.edits().catch(() => null);
    // Another part by now, or she chose hers while the page took its time.
    if (this.saver.current !== current || !current?.changedOutside) return;
    const tried = edits !== null && this.version(edits);
    // Without a version of hers she goes on only when none can be made and she was told so.
    if (this.versioned === says(this.words ?? []) || (tried && !told)) return this.seeTheirs();
    // The question says that hers is not kept, and she chooses again.
    this.versioned = null;
    this.ask();
  };

  /**
   * Puts her text in a version and leaves the file as it is. Whether it could be tried, which it cannot when the engine let the part go
   * since the page was asked. A space may keep no versions, and the practice guide has none.
   */
  private version(edits: BlockEdit[]): boolean {
    const { work, part } = this.place.current as Place;
    const text = says(this.words ?? []);
    if (part === GUIDE_ID || text === this.versioned) return true;
    try {
      if (this.space.keepUnsavedText(work, part, JSON.stringify(edits))) this.versioned = text;
      return true;
    } catch {
      // The record of errors has it, as every call of the bridge that fails.
      return false;
    }
  }

  /** Shows the file as it is now in place of the editor's text: her choice, or a page that no longer holds any. */
  private readonly seeTheirs = (): void => {
    const { opened } = this;
    const place = this.place.current;
    if (!place || !opened || !('part' in opened)) return;
    const now = this.read(place);
    // There is no other text to see by now: hers stays, and she is asked again.
    if (!now) return this.words ? this.ask() : this.show(place);
    this.opened = openedAs(opened.shown.key, now);
    this.saver.current?.reread(now.revision);
    this.letGo();
    this.desk.changed();
  };

  /** Her text goes over the one the file holds now, which the engine opens first; a file that is gone is put back. Whether there is one. */
  readonly keepMine = (): boolean => {
    const held = this.place.current;
    if (held && !this.stamp()) outcomeOfCall(() => this.space.recoverPart(held.work, held.part));
    const now = this.openAgain();
    if (!now) return false;
    // What the engine wrote there itself, a sync's text or a proposal she accepted, only waits for its version until now.
    this.space.recordVersion();
    this.saver.current?.keepMine(now.revision);
    void this.saver.current?.flush();
    return true;
  };

  /** What to ask her, if anything: the file may change again meanwhile, and one that is back as she read it leaves nothing to ask. */
  ask(): void {
    const current = this.saver.current;
    const asks = current?.changedOutside ?? false;
    const stamp = asks ? this.stamp() : null;
    if (stamp && stamp.revision === current?.revision) return void this.keepMine();
    const theirs = asks ? (stamp ? { ...stamp, kept: this.versioned !== null } : 'gone') : null;
    if (theirs === this.theirs) return;
    this.theirs = theirs;
    this.desk.changed();
  }

  /**
   * Opens the part again under the text the page has: the page takes the names the engine gives its blocks now, so that a save goes
   * over what the engine holds, and the screen reads what the part is. The saver keeps the revision she wrote over: a file that says
   * something else by now is asked about, never written over.
   */
  private openAgain(): Part | null {
    const now = this.place.current && this.read(this.place.current);
    if (!now) return null;
    this.desk.page()?.send({ type: 'renumber', blocks: now.blocks });
    if (this.opened && 'part' in this.opened) this.opened = { ...this.opened, part: now };
    this.desk.changed();
    return now;
  }

  /**
   * Sees that the engine holds the part the page shows, as a save asks. A sync may have taken it to another place, and the screen goes
   * with it: the one it had may be another part's by now. Or the engine let it go (a change of the tree is taken back, a level comes or
   * goes), and it is opened again.
   */
  private hold(): void {
    const held = this.place.current;
    // The practice guide is no part, and its saves ask for none.
    if (!held || held.part === GUIDE_ID) return;
    const at = holder === this ? this.whereItIs() : null;
    if (!at) this.openAgain();
    else if (!isAt(at, held)) {
      this.place.current = at;
      moveWords(this.kept(held), this.kept(at));
      this.keep();
      // Unless she has just asked for another one.
      if (isAt(held, this.desk.asked())) this.goTo(at);
      void this.saver.current?.flush();
    }
  }

  private goTo(place: Place): void {
    this.desk.go({ ...place, title: this.title });
  }

  private isShown({ shown }: Held): boolean {
    return this.opened !== null && 'part' in this.opened && this.opened.shown === shown;
  }

  private heard({ edits }: Held): void {
    if (!this.words) this.since = Date.now();
    // The page names every block it sends.
    this.words = edits.flatMap((edit) => blockOfEdit(edit, () => '') ?? []);
  }

  /** Where the device keeps what waits for a part. */
  private kept(place: Place): WordsPlace {
    return { space: this.space.linkedSpace?.() ?? null, ...place };
  }

  /** Puts on the device what the file does not have. Whether all of it is in one of the two. */
  private keep(): boolean {
    const { opened, words } = this;
    const [saver, place] = [this.saver.current, this.place.current];
    if (saver?.state !== 'unsaved') return true;
    if (!words || !place || !opened || !('part' in opened)) return false;
    this.since = Date.now();
    const { revision } = saver;
    const as = { ...opened.part, preparation: null, catalogue: null, verse: opened.shown.verse, revision, blocks: words };
    return holdWords({ ...this.kept(place), as, kept: this.versioned === says(words) });
  }

  /** The file has her words, or she chose the ones it has. */
  private letGo(): void {
    this.words = null;
    this.versioned = null;
    if (this.place.current) dropWords(this.kept(this.place.current));
  }

  /** What waits on the device for this part, unless its file says the same by now: the app was closed as it was saved. */
  private waiting(place: Place, file: Part | null): HeldWords | null {
    const hers = heldWords(this.kept(place));
    if (!hers || !file || says(hers.as.blocks) !== says(file.blocks)) return hers;
    dropWords(this.kept(place));
    return null;
  }

  private saverFrom(revision: string): PartSaver {
    const ports = {
      edits: () => this.edits(),
      save: (edits: BlockEdit[], over: string, keepMine: boolean) => this.save(edits, over, keepMine),
      acknowledge: (edits: BlockEdit[]) => this.desk.page()?.send({ type: 'acknowledge', edits }),
      changed: () => this.desk.changed(),
    };
    return new PartSaver(ports, revision, WINDOW_TIMERS);
  }

  private async edits(): Promise<BlockEdit[]> {
    this.hold();
    // The last one may have been refused over names that are no longer the engine's.
    if (this.saver.current?.refusal === 'failed') this.openAgain();
    const held = await (this.desk.page() as EditorHandle).edits();
    if (!this.isShown(held)) throw new Error('the page still has another text');
    this.heard(held);
    // Where the comments sit in the text she edited goes with the save, so that they follow her words.
    this.review = held.review;
    return held.edits;
  }

  private save(edits: BlockEdit[], revision: string, keepMine: boolean): Saved {
    const { work, part } = this.place.current as Place;
    const saved = written(() => this.space.savePart(work, part, JSON.stringify(edits), revision, keepMine, this.review ? JSON.stringify(this.review) : undefined));
    // She is asked which text to go on with, and neither may be lost: the engine has put the other one in a version.
    if (saved.result === 'conflict') this.version(edits);
    if (saved.result === 'saved') {
      this.letGo();
      notifySaved(work);
    } else this.keep();
    // The engine holds it locked, whatever it was when it was opened: the screen says so, with the way to open it again.
    if (saved.result === 'locked') this.openAgain();
    // Where there is no file to write, trying again would do nothing: she is asked, as when it says something else.
    return saved.result === 'failed' && !this.stamp() ? { result: 'conflict' } : saved;
  }

  /** The part as the engine opens it, or null when it cannot. The screen never turns the file into text of its own. */
  private read({ work, part }: Place): Part | null {
    try {
      const read = parsePart(this.space.openPart(work, part));
      holder = this;
      return read.label === part && this.title ? { ...read, label: this.title } : read;
    } catch {
      return null;
    }
  }

  /** The file of the part as it is now, or null when it is not there. */
  private stamp() {
    try {
      const { work, part } = this.place.current as Place;
      return this.space.partStamp(work, part);
    } catch {
      return null;
    }
  }

  /** Where the part the engine holds open for the editor is now. */
  private whereItIs(): Place | null {
    try {
      return JSON.parse(this.space.openPlace() ?? 'null') as Place | null;
    } catch {
      return null;
    }
  }
}

/** What a save came to; one the engine would not take up is one that did not go through. */
function written(save: () => Parameters<typeof savedFrom>[0]): Saved {
  try {
    return savedFrom(save());
  } catch (error) {
    return { result: 'failed', detail: String(error) };
  }
}
