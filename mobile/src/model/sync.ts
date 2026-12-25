// Keeping the phone and its Mac the same, without the phone: what Ajustes says about it in few words, how a text both sides changed is
// laid out for the sheet, when a sync runs and when the first copy starts. Pure, so Jest can run it.
import { hub, sync as words } from './copy';
import { problemOfError, refusalOf, type LinkState } from './link';

/** One passage both sides changed (`Hunk` in the engine). */
export interface Hunk {
  readonly base: string;
  readonly mac: string;
  readonly phone: string;
}

/** One side's version of a note both changed (`Comment` in the engine, of which the sheet reads her words and how it stands). */
export interface NoteVersion {
  readonly rationale: string;
  readonly status: 'open' | 'accepted' | 'rejected' | 'resolved';
}

/** A note of a part both sides changed (`NoteConflict` in the engine): her version and the Mac's, none for the side that deleted it. */
export interface NoteConflict {
  readonly id: string;
  readonly mine: NoteVersion | null;
  readonly mac: NoteVersion | null;
}

/** A text both sides changed, or a note of a part, as `Space.syncState` returns it. */
export interface ConflictView {
  readonly path: string;
  readonly binary: boolean;
  readonly hunks: readonly Hunk[];
  readonly hasMac: boolean;
  /** What tells what is shown from anything else: her choice carries it. */
  readonly stamp: string;
  /** Set when what both changed is one of the part's notes. */
  readonly note?: NoteConflict;
}

/** A file, or a folder with all it holds, that did not travel, and why (`LeftView` in the engine). */
export interface LeftOut {
  /** Its path in the space; empty for the whole space. */
  readonly path: string;
  readonly reason: string;
  /** Whether it is so on the Mac, and not here. */
  readonly onTheMac: boolean;
}

/** What the phone holds that the Mac does not, and what waits for her choice (`SyncState` in the engine). */
export interface SyncStateView {
  readonly files: number;
  readonly snapshots: number;
  readonly based: boolean;
  readonly conflicts: readonly ConflictView[];
  readonly left: readonly LeftOut[];
}

/** How far the sync that runs has got (`SyncProgress` in the engine). */
export interface Progress {
  readonly stage: 'looking' | 'sending' | 'merging' | 'receiving';
  readonly done: number;
  readonly total: number;
}

export const NO_SYNC: SyncStateView = { files: 0, snapshots: 0, based: false, conflicts: [], left: [] };

export function parseSyncState(json: string): SyncStateView {
  try {
    const value = JSON.parse(json) as Partial<SyncStateView>;
    return {
      files: Number(value.files ?? 0),
      snapshots: Number(value.snapshots ?? 0),
      based: Boolean(value.based),
      conflicts: Array.isArray(value.conflicts) ? value.conflicts : [],
      left: Array.isArray(value.left) ? value.left : [],
    };
  } catch {
    return NO_SYNC;
  }
}

export function parseProgress(json: string | undefined): Progress | null {
  if (!json) return null;
  try {
    const value = JSON.parse(json) as Progress;
    return typeof value.stage === 'string' ? value : null;
  } catch {
    return null;
  }
}

/** Puts values in the `{gaps}` of a phrase. */
export const fill = (text: string, values: object): string => text.replace(/\{(\w+)\}/g, (_, key: string) => String((values as Record<string, unknown>)[key] ?? ''));

/** What the line under the Mac's row says. */
export type SyncKind = 'none' | 'offline' | 'upToDate' | 'pending' | 'running' | 'choose' | 'left' | 'problem';

/** Why the last sync did not finish, in the words of `sync.problems`. */
export type SyncProblem = keyof typeof words.problems;

/** What a failed sync tells her. Null when it is about the Mac itself (away, slow, another version, not paired): the link says that. */
export function syncProblemOf(error: unknown): SyncProblem | null {
  const reason = refusalOf(error);
  if (reason !== null) return reason in words.problems ? (reason as SyncProblem) : 'failed';
  const problem = problemOfError(error);
  if (problem === 'dropped') return 'dropped';
  if (problem !== 'failed') return null;
  return /\bChanged\b/.test(String(error)) ? 'changed' : 'failed';
}

export interface SyncLine {
  readonly kind: SyncKind;
  readonly text: string;
  /** Why nothing passes and what she can do, below the text. */
  readonly detail?: string;
}

export interface Standing {
  readonly state: SyncStateView;
  readonly running: boolean;
  readonly progress: Progress | null;
  readonly link: LinkState;
  /** Why the last sync did not finish, until one does. */
  readonly problem?: SyncProblem | null;
}

export const chooseText = (count: number): string => fill(count === 1 ? words.choose.one : words.choose.many, { count });

/** The progress of a running sync, in a few words. */
export function progressText(progress: Progress | null): string {
  if (!progress) return words.running;
  switch (progress.stage) {
    case 'looking':
      return words.looking;
    case 'merging':
      return words.merging;
    case 'sending':
      return progress.total > 0 ? fill(words.sending, progress) : words.running;
    case 'receiving':
      return progress.total > 0 ? fill(words.receiving, progress) : words.running;
  }
}

/** The one line of Ajustes › Conexiones: a text that waits for her comes first, then a sync that runs, then what is left to pass. */
export function syncLine({ state, running, progress, link, problem }: Standing): SyncLine {
  if (link.kind === 'none') return { kind: 'none', text: '' };
  if (running) return { kind: 'running', text: progressText(progress) };
  if (state.conflicts.length > 0) return { kind: 'choose', text: chooseText(state.conflicts.length) };
  if (link.kind === 'offline') return { kind: 'offline', text: hub.state.offline };
  if (link.kind !== 'connected' && link.kind !== 'checking') return { kind: 'offline', text: words.notPassed, detail: words.link[link.kind] };
  if (problem) return { kind: 'problem', text: words.notPassed, detail: words.problems[problem] };
  if (state.files > 0 || state.snapshots > 0) return { kind: 'pending', text: words.pending };
  if (state.left.length > 0) return { kind: 'left', text: fill(state.left.length === 1 ? words.left.one : words.left.many, { count: state.left.length }) };
  return { kind: 'upToDate', text: words.upToDate };
}

/** The path as the work it belongs to and the part inside it. */
export function splitPath(path: string): { work: string; part: string } {
  const at = path.indexOf('/');
  return at < 0 ? { work: '', part: path } : { work: path.slice(0, at), part: path.slice(at + 1) };
}

export interface Names {
  readonly workTitle: (workId: string) => string | undefined;
  readonly partLabel: (workId: string, partId: string) => string | undefined;
  /** The title of a note of the notebook, by the path of its file inside the work. */
  readonly noteTitle?: (workId: string, path: string) => string | undefined;
}

const stem = (file: string): string => (file.split('/').pop() ?? file).replace(/\.md$/, '');

/** What a text is called on the sheet: the part's own name, or the work's, or the file's. */
export function conflictName(path: string, names: Names): string {
  const { work, part } = splitPath(path);
  const note = part.startsWith('notebook/notes/') ? names.noteTitle?.(work, part) : undefined;
  return names.partLabel(work, part) ?? note ?? (part === 'index.md' ? names.workTitle(work) : undefined) ?? stem(path);
}

export interface LeftRow {
  readonly key: string;
  readonly name: string;
  readonly why: string;
  readonly where: string;
}

/** The most rows Ajustes draws of what did not travel; the rest is said by its number. */
const LEFT_ROWS = 50;

/** What did not travel, for Ajustes: what each file is called, why, and on which of the two devices it is so. */
export function leftRows(state: SyncStateView, names: Names): { rows: readonly LeftRow[]; more: string | null } {
  const why: Readonly<Record<string, string>> = words.left.why;
  const rows = state.left.slice(0, LEFT_ROWS).map((out) => ({
    key: out.path,
    name: out.path ? conflictName(out.path, names) : words.left.everything,
    why: why[out.reason] ?? words.left.other,
    where: out.onTheMac ? words.left.onTheMac : words.left.here,
  }));
  const more = state.left.length - rows.length;
  return { rows, more: more > 0 ? fill(words.left.more, { count: more }) : null };
}

export interface SheetRow {
  readonly key: string;
  readonly mine: string;
  readonly mac: string;
}

export interface SheetItem {
  readonly path: string;
  /** The note both changed, when it is a note: her choice settles that note. */
  readonly noteId: string | null;
  /** What her choice carries, so that it settles what she is shown and nothing else. */
  readonly stamp: string;
  readonly name: string;
  readonly title: string;
  readonly lead: string;
  readonly hint: string;
  readonly rows: readonly SheetRow[];
  /** A text that cannot be drawn: she can only keep one of the two whole. */
  readonly note: string | null;
  readonly canKeepMac: boolean;
}

const trimEnd = (text: string): string => text.replace(/\s+$/, '');

/** One side's version of a note, in the sheet's words: what it says and, once decided, how it stands; or that it was deleted. */
export function noteText(version: NoteVersion | null, deleted: string): string {
  if (!version) return deleted;
  const standing = version.status === 'open' ? null : words.sheet.noteStatus[version.status];
  return standing ? `${trimEnd(version.rationale)} · ${standing}` : trimEnd(version.rationale);
}

/** The sheet's content for a note both changed: her version and the Mac's of the note. */
function noteItem(conflict: ConflictView, note: NoteConflict, name: string): SheetItem {
  return {
    path: conflict.path,
    noteId: note.id,
    stamp: conflict.stamp,
    name,
    title: fill(words.sheet.noteTitle, { name }),
    lead: words.sheet.noteLead,
    hint: words.sheet.noteHint,
    rows: [{ key: note.id, mine: noteText(note.mine, words.sheet.deletedMine), mac: noteText(note.mac, words.sheet.deletedMac) }],
    note: null,
    canKeepMac: true,
  };
}

/** The sheet's content for one text: her version and the Mac's of each passage, without the line breaks that end them. */
export function sheetItem(conflict: ConflictView, names: Names): SheetItem {
  const name = conflictName(conflict.path, names);
  if (conflict.note) return noteItem(conflict, conflict.note, name);
  const rows = conflict.binary ? [] : conflict.hunks.map((hunk, index) => ({ key: `${index}`, mine: trimEnd(hunk.phone), mac: trimEnd(hunk.mac) }));
  return {
    path: conflict.path,
    noteId: null,
    stamp: conflict.stamp,
    name,
    title: fill(words.sheet.title, { name }),
    lead: words.sheet.lead,
    hint: words.sheet.hint,
    rows,
    note: conflict.binary ? words.sheet.binary : null,
    canKeepMac: conflict.hasMac,
  };
}

/** The conflict of a part, when its text is one of those waiting, for the quiet mark on its row. A note of the part that waits is
 * settled on the sheet and does not mark the text. */
export function conflictOf(state: SyncStateView, work: string, part: string): ConflictView | undefined {
  return state.conflicts.find((conflict) => conflict.path === `${work}/${part}` && !conflict.note);
}

// ---- When a sync runs ----

export type Why = 'foreground' | 'saved' | 'choice' | 'first-copy' | 'manual' | 'retry';

/** How long after a save the sync waits, so that typing is not interrupted and several saves go together. */
export const AFTER_SAVE_MS = 5_000;

/** How often, with the app open, a Mac that was away is looked for and what did not pass is tried again. */
export const RETRY_MS = 30_000;

/** The Mac was met and nothing can pass now, which may change without the phone doing anything. */
export const isAway = (link: LinkState): boolean => link.kind === 'offline' || link.kind === 'slow' || link.kind === 'otherSpace';

/** What stopped a sync and passes by itself. The rest waits for her: trying again would find the same. */
export const isPassing = (problem: SyncProblem | null): boolean => problem === null || ['otherSpace', 'noSpace', 'busy', 'changed', 'dropped'].includes(problem);

export interface Situation {
  readonly running: boolean;
  readonly link: LinkState;
  /** There is a Mac to talk to. */
  readonly paired: boolean;
}

/** A sync never runs on top of another and never when the Mac is not reachable. */
export function mayRun(situation: Situation): boolean {
  return situation.paired && !situation.running && situation.link.kind === 'connected';
}

export interface Clock {
  readonly set: (run: () => void, ms: number) => unknown;
  readonly clear: (handle: unknown) => void;
}

/** Asks for syncs and runs them by the rule: at once when the app comes forward, a few seconds after a save (the last save restarts the
 * wait), and only when `mayRun`. A request that cannot run now is owed: it runs once the sync that is running ends, or the Mac is back. */
export class SyncSchedule {
  private waiting: unknown = null;
  private owed = false;
  private stopped = false;

  constructor(
    private readonly run: (why: Why) => void,
    private readonly situation: () => Situation,
    private readonly clock: Clock,
    private readonly delay: number = AFTER_SAVE_MS,
  ) {}

  ask(why: Why): void {
    if (why === 'saved') {
      this.cancel();
      this.waiting = this.clock.set(() => {
        this.waiting = null;
        this.start('saved');
      }, this.delay);
      return;
    }
    this.cancel();
    this.start(why);
  }

  private start(why: Why): void {
    this.owed = !mayRun(this.situation());
    if (this.owed) return;
    this.stopped = false;
    this.run(why);
  }

  /** The sync that ran ended: well, or stopped by something that passes. What was asked while it ran is run now, unless it was stopped:
   * then the next try is a later one. */
  ended(how: 'well' | 'stopped' | 'refused'): void {
    this.stopped = how === 'stopped';
    if (how === 'well' && this.owed) this.start('retry');
  }

  /** The Mac answers: what could not be asked while it was away is asked now. */
  met(): void {
    if (this.owed && !this.stopped) this.start('retry');
  }

  /** Time went by with the app open: what is owed or was stopped is tried again. */
  again(): void {
    if ((this.owed || this.stopped) && this.waiting === null) this.start('retry');
  }

  cancel(): void {
    if (this.waiting !== null) this.clock.clear(this.waiting);
    this.waiting = null;
  }
}

// ---- The first copy ----

export interface Beginning {
  readonly paired: boolean;
  readonly works: number;
  /** The phone has met the Mac before: a sync has set its base. */
  readonly based: boolean;
  readonly running: boolean;
  readonly link: LinkState;
  /** The last try did not finish: the next one is hers, or the next time the app comes forward. */
  readonly failed?: boolean;
}

/** A phone with no works that has a paired Mac asks it for its author space by itself. */
export function startsFirstCopy(now: Beginning): boolean {
  return mayRun(now) && now.works === 0 && !now.based && !now.failed;
}

/** While it runs the library says so quietly, and does not push her to start a tree. */
export function firstCopyLine(now: { paired: boolean; works: number; running: boolean; progress: Progress | null; problem?: SyncProblem | null }): string | null {
  if (!now.paired || now.works > 0) return null;
  if (!now.running) return now.problem ? words.problems[now.problem] : null;
  return now.progress?.stage === 'receiving' && now.progress.total > 0 ? progressText(now.progress) : words.firstCopy;
}
