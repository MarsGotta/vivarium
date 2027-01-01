// Plain TypeScript, no framework: what the screens of the copy in the cloud say, worked out from what the engine tells.
import { es, fill } from '../../copy/es';
import type { CloudArriving, CloudChangeDetail, CloudDay, CloudFile, CloudProgress, CloudQuestion, CloudStatus, FileChange, OutsidePassage } from '../../engine/bindings';
import { nearDay } from '../dates';
import { fieldLabel } from '../writing/outside-files';
import { plainText } from '../plain';
import { calendarOf, clockOf, daysBefore } from '../time';

const copy = es.cloud;

/** «hoy, a las 9:41», «ayer, a las 22:10» or «el jueves 10». */
export function whenWords(seconds: number, now: number): string {
  const day = nearDay(seconds, now);
  if (daysBefore(seconds, now) >= 2) return day;
  const { time, hour } = clockOf(seconds);
  return fill(hour === 1 ? copy.atOne : copy.at, { day, time });
}

/** «Ahora mismo», «Hace 4 minutos», and after an hour when it was. */
function agoWords(seconds: number, now: number): string {
  const minutes = Math.floor((now - seconds) / 60);
  if (minutes < 1) return copy.state.now;
  if (minutes < 60) return minutes === 1 ? copy.state.minute : fill(copy.state.minutes, { count: String(minutes) });
  return fill(copy.upTo, { when: whenWords(seconds, now) });
}

export function pendingWords(count: number): string {
  return count === 1 ? copy.state.pendingOne : fill(copy.state.pending, { count: String(count) });
}

const MEGABYTE = 1024 * 1024;

/** A file's name as a line can say it. */
const readableName = (path: string): string => path.slice(path.lastIndexOf('/') + 1).replace(/[\n\r]+/g, ' ');

function leftWhy({ path, bytes, why }: CloudFile): string {
  const words = { tooBig: copy.tooBigWhy, name: copy.leftName, link: copy.leftLink, unread: copy.leftUnread, deep: copy.leftDeep, tooLong: copy.leftLong, unwritten: copy.leftUnwritten }[why];
  return fill(words, { name: readableName(path), size: String(Math.round(bytes / MEGABYTE)) });
}

export interface LeftOutList {
  readonly title: string;
  readonly files: readonly { readonly path: string; readonly why: string }[];
}

function leftList(files: readonly CloudFile[], one: string, many: string): LeftOutList[] {
  if (files.length === 0) return [];
  const title = files.length === 1 ? one : fill(many, { count: String(files.length) });
  return [{ title, files: files.map((file) => ({ path: file.path, why: leftWhy(file) })) }];
}

/** The files that stay on one side, each with why: what has not been brought apart from what does not go. */
export function leftOutWords(files: readonly CloudFile[]): LeftOutList[] {
  const waits = (file: CloudFile): boolean => file.why === 'unwritten';
  return [
    ...leftList(files.filter(waits), copy.notBroughtOne, copy.notBrought),
    ...leftList(files.filter((file) => !waits(file)), copy.tooBigOne, copy.tooBig),
  ];
}

/** `goOn` is her own press on a download she stopped; `retry`, on one that failed. */
export type StateWayOut = 'retry' | 'goOn' | 'signIn' | 'gone' | 'icloud';

export interface StateView {
  readonly icon: string;
  readonly title: string;
  readonly detail: string;
  /** Drawn in grey: nothing is happening with the copy. */
  readonly quiet: boolean;
  readonly wayOut: StateWayOut | null;
}

interface Look {
  /** Drawn in grey: nothing is happening with the copy. */
  readonly quiet?: boolean;
  readonly wayOut?: StateWayOut;
}

const view = (icon: string, title: string, detail: string, look: Look = {}): StateView =>
  ({ icon, title, detail, quiet: look.quiet ?? false, wayOut: look.wayOut ?? null });

const quiet: Look = { quiet: true };

function waitingView({ pending, caughtUpAt }: CloudStatus, now: number): StateView {
  if (pending > 0) return view('cloud-off', pendingWords(pending), copy.state.pendingWhy, quiet);
  return view('cloud-off', copy.state.upToDate, caughtUpAt === null ? '' : agoWords(caughtUpAt, now), quiet);
}

/** How far the space itself has come, while it is brought from its copy. Null for one that is whole. */
export function spaceComing({ state }: CloudStatus): CloudProgress | null {
  const progress = state.type === 'catchingUp' ? state.progress : null;
  return progress?.voice || progress?.trees ? progress : null;
}

/**
 * «Subiendo tu obra» the first time, «Trayendo tu obra» while the space itself is coming, and «Trayendo 2 cambios de tu iPhone» while
 * something of another device is.
 */
function catchingView(status: CloudStatus, now: number): StateView {
  const { state } = status;
  const { progress, incoming } = state.type === 'catchingUp' ? state : { progress: null, incoming: null };
  if (incoming) {
    const device = incoming.device ? fill(copy.question.yourDevice, { device: incoming.device }) : copy.question.otherDevice;
    const title = fill(incoming.changes === 1 ? copy.state.incomingOne : copy.state.incoming, { count: String(incoming.changes), device });
    return view('cloud-download', title, capitalized(whenWords(incoming.at, now)));
  }
  if (!progress?.total) return view('cloud-upload', copy.state.catchingUp, copy.state.catchingWhy);
  const reach = { done: String(progress.done), total: String(progress.total) };
  if (spaceComing(status)) return view('cloud-download', copy.bring.bringing, fill(copy.bring.files, reach));
  return view('cloud-upload', copy.state.uploading, fill(copy.state.uploadingWhy, reach));
}

const capitalized = (text: string): string => `${text.charAt(0).toUpperCase()}${text.slice(1)}`;

function signInView({ pending, github }: CloudStatus): StateView {
  const why = pending === 0 ? copy.state.signInWhy
    : pending === 1 ? copy.state.signInPendingOne : fill(copy.state.signInPending, { count: String(pending) });
  return view('cloud-alert', github ? copy.github.signIn : copy.state.signIn, why, { quiet: true, wayOut: 'signIn' });
}

const stopped = (title: string, detail: string, wayOut: StateWayOut): StateView => view('cloud-alert', title, detail, { quiet: true, wayOut });

type Draw = (status: CloudStatus, now: number) => StateView | null;

const DRAWN: Readonly<Record<CloudStatus['state']['type'], Draw>> = {
  notConnected: () => null,
  upToDate: ({ caughtUpAt }, now) => view('cloud-check', copy.state.upToDate, caughtUpAt === null ? copy.state.now : agoWords(caughtUpAt, now)),
  catchingUp: catchingView,
  notBrought: () => stopped(copy.state.notBrought, copy.state.notBroughtWhy, 'retry'),
  waiting: waitingView,
  failed: () => stopped(copy.state.failed, copy.state.failedWhy, 'retry'),
  signIn: signInView,
  gone: ({ github }) => stopped(github ? copy.github.gone : copy.state.gone, copy.state.goneWhy, 'gone'),
  noRoom: () => stopped(copy.state.noRoom, copy.state.noRoomWhy, 'retry'),
  inICloud: () => stopped(copy.state.icloud, copy.state.icloudWhy, 'icloud'),
};

/** A download that did not end: she stopped it, or the connection did. */
function unfinishedView({ done, total, stopped: hers }: NonNullable<CloudStatus['cut']>): StateView {
  const reach = { done: String(done), total: String(total) };
  if (hers) return stopped(copy.bring.stopped, fill(copy.bring.stoppedWhy, reach), 'goOn');
  return stopped(copy.bring.cut, fill(copy.bring.cutWhy, reach), 'retry');
}

/** The line of the page that says how the copy is, and the way out it offers. Null while there is no copy. */
export function stateView(status: CloudStatus, now: number): StateView | null {
  // A download that was cut is finished, never connected anew. When the copy no longer takes her key, getting in again comes first.
  const cut = status.state.type === 'signIn' ? null : stoppedShort(status);
  if (cut) return unfinishedView(cut);
  return DRAWN[status.state.type](status, now);
}

export interface BarView {
  readonly icon: string;
  readonly text: string;
  /** Carries Salud's warning dot: she has something to do. */
  readonly warns: boolean;
}

const NEEDS_HER: readonly string[] = ['failed', 'signIn', 'gone', 'noRoom', 'inICloud', 'notBrought'];

/** How far a download got, when it was cut and is not going on now. */
function stoppedShort({ cut, state }: CloudStatus): CloudStatus['cut'] {
  return state.type === 'catchingUp' ? null : cut;
}

/** What stands beside «Guardado». Nothing while there is no copy. */
export function barView(status: CloudStatus): BarView | null {
  const { type } = status.state;
  if (NEEDS_HER.includes(type) || stoppedShort(status)) return { icon: 'cloud-alert', text: copy.bar.check, warns: true };
  if (status.questions.length > 0) return { icon: 'git-compare', text: copy.bar.questions, warns: false };
  if (type === 'notConnected') return null;
  if (type === 'catchingUp') return { icon: 'cloud-upload', text: copy.bar.catchingUp, warns: false };
  if (status.pending > 0) return { icon: 'cloud-off', text: pendingWords(status.pending), warns: false };
  return { icon: 'cloud-check', text: copy.bar.upToDate, warns: false };
}

/** The state said in a word or two beside the menu's entry. */
export function menuWord(status: CloudStatus): string {
  const bar = barView(status);
  if (!bar) return '';
  if (bar.warns) return copy.bar.check;
  return status.state.type === 'upToDate' && status.questions.length === 0 ? copy.state.upToDate : bar.text;
}

export function deviceIcon(name: string, here: boolean): string {
  if (here) return 'laptop';
  if (/iphone/i.test(name)) return 'smartphone';
  return /ipad/i.test(name) ? 'tablet' : 'laptop';
}

/** «Hoy», «Ayer» or «Domingo 13» for a day written `YYYY-MM-DD`. */
export function dayTitle(day: string, now: number): string {
  const noon = Date.parse(`${day}T12:00:00`) / 1000;
  const before = daysBefore(noon, now);
  if (before === 0) return copy.today;
  if (before === 1) return copy.yesterday;
  const { weekday, day: number } = calendarOf(noon);
  const name = es.when.weekdays[weekday] ?? '';
  return `${capitalized(name)} ${number}`;
}

/** Where a file of the space opens: a place of a work, one of the author's pages, or nowhere. */
export type Destination =
  | { readonly kind: 'branch' | 'root' | 'entry' | 'document'; readonly workId: string; readonly id: string }
  | { readonly kind: 'voice' | 'practice' };

/** The `index.md` at the top of a tree says what the tree is (its name, its state): no text of hers, and nothing to open. */
const isTreeFile = (path: string): boolean => /^(?!(voice|practice|skills|\.vivarium)\/)[^/]+\/index\.md$/.test(path);

export function destinationOf(path: string): Destination | null {
  if (!path.endsWith('.md')) return null;
  const [top = '', ...rest] = path.split('/');
  if (top === 'voice') return { kind: 'voice' };
  if (top === 'practice') return { kind: 'practice' };
  if (rest.length === 0 || top === 'skills' || top === '.vivarium' || isTreeFile(path)) return null;
  const kind = kindOf(rest);
  return kind === null ? null : { kind, workId: top, id: rest.join('/') };
}

/** What a file of a work is, by the folder of the work it is in. */
function kindOf([folder = '', ...deeper]: readonly string[]): 'branch' | 'root' | 'entry' | 'document' | null {
  if (deeper.length === 0) return 'document';
  if (folder === 'branches') return 'branch';
  if (folder === 'roots') return 'root';
  return folder === 'notebook' ? 'entry' : null;
}

/** What a file is called when the engine found no name in it: its kind, never its file name. */
export function kindName(path: string): string {
  return copy.kind[isTreeFile(path) ? 'tree' : destinationOf(path)?.kind ?? 'other'];
}

const isNote = (path: string): boolean => path.includes('/notebook/');

function fileIcon(path: string): string {
  const to = destinationOf(path);
  if (to?.kind === 'root') return 'user';
  if (isNote(path)) return 'sticky-note';
  return to?.kind === 'voice' ? 'feather' : 'file-text';
}

function whatHappened({ path, kind, summary }: FileChange): string {
  const words = copy.change_;
  if (isNote(path)) return { added: words.noteAdded, changed: words.noteChanged, removed: words.noteRemoved }[kind];
  return summary ? counted(copy.summary[summary.what], summary.count) : words[kind];
}

const counted = ([one, many]: readonly [string, string], count: number): string => (count === 1 ? one : fill(many, { count: String(count) }));

const isNewDecision = ({ path, kind }: FileChange): boolean => kind === 'added' && path.includes('/notebook/decisions/');

export interface ChangeRow {
  readonly key: string;
  readonly id: string;
  readonly path: string;
  readonly at: number;
  readonly here: boolean;
  readonly device: string;
  readonly icon: string;
  readonly title: string;
  readonly sub: string;
  /** The folder of the tree this version deleted, when it did. */
  readonly removedTree: string | null;
  /** How many texts went with it. */
  readonly removedTexts: number;
  /** What the tree calls a text of it. */
  readonly level: FileChange['level'];
  /** The titles of the decisions it added: a row for them has nothing else to show. */
  readonly decisions: readonly string[];
}

export interface ChangeGroup { readonly day: string; readonly rows: readonly ChangeRow[] }

type Change = CloudDay['changes'][number];

/** «tu iPhone», or «este Mac» for what was written here. */
const deviceWords = (device: string | null): string => (device === null ? copy.joined.thisMac : fill(copy.question.yourDevice, { device }));

export const joinedFrom = (device: string | null): string => fill(copy.joined.from, { device: deviceWords(device) });

function joinedWords({ joined }: FileChange): string | null {
  const [first, second] = joined;
  if (!first || !second) return null;
  const words = first.count === 1 ? copy.joined.one : copy.joined.many;
  return fill(words, { first: String(first.count), device: deviceWords(first.device), count: String(second.count), other: deviceWords(second.device) });
}

function titleOf(file: FileChange): string {
  if (isTreeFile(file.path)) return file.tree ?? file.title ?? copy.kind.tree;
  return file.title ?? kindName(file.path);
}

/** A text of the tree that this version took away: not what a folder says of itself, nor the notes of its plan. */
const isGoneText = (tree: string) => ({ path, kind }: FileChange): boolean =>
  kind === 'removed' && path.startsWith(`${tree}/branches/`) && path.endsWith('.md') && !/\/(branch|index|log|notes)\.md$/.test(path);

/** A tree itself, what the devices joined by themselves, or else what the file is. */
function rowIcon(file: FileChange): string {
  if (isTreeFile(file.path)) return 'trees';
  return joinedWords(file) ? 'git-merge' : fileIcon(file.path);
}

function rowSub(file: FileChange): string {
  const words = copy.change_;
  if (isTreeFile(file.path)) return { added: words.treeAdded, changed: words.treeChanged, removed: words.treeRemoved }[file.kind];
  return joinedWords(file) ?? [file.tree, whatHappened(file)].filter(Boolean).join(' · ');
}

function rowOf(change: Change, file: FileChange): ChangeRow {
  const removedTree = change.removedTree !== null && file.path === `${change.removedTree}/index.md` ? change.removedTree : null;
  return {
    key: `${change.id}:${file.path}`,
    id: change.id,
    path: file.path,
    at: change.at,
    here: change.here,
    device: change.here ? copy.thisMac : change.device ?? copy.question.otherDevice,
    icon: rowIcon(file),
    title: titleOf(file),
    sub: rowSub(file),
    removedTree,
    removedTexts: removedTree === null ? 0 : change.files.filter(isGoneText(removedTree)).length,
    level: file.level,
    decisions: [],
  };
}

/** What the button of a change says, by what it opens: «Abrir la parte», «Abrir la raíz», «Abrir Decisiones». */
export function openWords({ path, level, decisions }: ChangeRow): string {
  const words = copy.change_;
  if (decisions.length > 0) return fill(words.openNamed, { name: copy.decisions.title });
  switch (destinationOf(path)?.kind) {
    case 'branch': return level ? fill(es.calendar.open, { the: es.calendar.the[level.gender], noun: level.noun }) : words.openText;
    case 'root': return words.openRoot;
    case 'entry': return words.openNote;
    case 'document': return words.openDocument;
    default: return words.open;
  }
}

/** What the detail of a deleted tree says of what went with it. */
export function removedWhy({ removedTexts }: ChangeRow): string {
  const words = copy.change_;
  return removedTexts === 0 ? words.treeRemovedWhy : fill(words.treeRemovedWith, { texts: counted(words.texts, removedTexts) });
}

/** One row for each thing that changed. A deleted tree is one row, not one for each of its files; settings files are not told. */
function rowsOf(change: Change): ChangeRow[] {
  const { removedTree } = change;
  const files = change.files.filter((file) => (removedTree !== null && file.path.startsWith(`${removedTree}/`)
    ? file.path === `${removedTree}/index.md`
    : !/\.(ya?ml|json|jsonl)$/.test(file.path)));
  return [...files.filter((file) => !isNewDecision(file)).map((file) => rowOf(change, file)), ...decisionRows(change, files)];
}

/** The decisions a version added are one line for each tree, as the board draws it. */
function decisionRows(change: Change, files: readonly FileChange[]): ChangeRow[] {
  const added = files.filter(isNewDecision);
  const trees = [...new Set(added.map((file) => file.path.split('/')[0]))];
  return trees.map((tree) => {
    const [first, ...rest] = added.filter((file) => file.path.split('/')[0] === tree) as [FileChange, ...FileChange[]];
    const count = counted([copy.decisions.one, copy.decisions.many], rest.length + 1);
    const decisions = [first, ...rest].map(titleOf);
    return { ...rowOf(change, first), icon: 'flag', title: copy.decisions.title, sub: [first.tree, count].filter(Boolean).join(' · '), decisions };
  });
}

export function changeGroups(days: readonly CloudDay[], now: number): ChangeGroup[] {
  const waiting = days.flatMap((day) => day.changes.filter((change) => change.waiting));
  return [
    { day: copy.pendingUp, rows: waiting.flatMap(rowsOf) },
    ...days.map((day) => ({ day: dayTitle(day.day, now), rows: day.changes.filter((change) => !change.waiting).flatMap(rowsOf) })),
  ].filter((group) => group.rows.length > 0);
}

export interface Piece { readonly text: string; readonly mark: 'add' | 'del' | null }

/** How many places in a row are the same, counting from the first. */
function alike(most: number, same: (at: number) => boolean): number {
  let count = 0;
  while (count < most && same(count)) count += 1;
  return count;
}

/** The largest table two runs are compared in: past it, one paragraph takes seconds and hundreds of megabytes. */
const MOST = 4_000_000;

/** The longest run of the same items, as pairs of their places. What both begin and end with is paired first; a middle too long to compare has none. */
function common<T>(a: readonly T[], b: readonly T[]): [number, number][] {
  const short = Math.min(a.length, b.length);
  const start = alike(short, (at) => a[at] === b[at]);
  const end = alike(short - start, (at) => a[a.length - 1 - at] === b[b.length - 1 - at]);
  const [x, y] = [a.slice(start, a.length - end), b.slice(start, b.length - end)];
  const middle = x.length * y.length > MOST ? [] : longest(x, y);
  return [
    ...Array.from({ length: start }, (_, at): [number, number] => [at, at]),
    ...middle.map(([i, j]): [number, number] => [i + start, j + start]),
    ...Array.from({ length: end }, (_, at): [number, number] => [a.length - end + at, b.length - end + at]),
  ];
}

function longest<T>(a: readonly T[], b: readonly T[]): [number, number][] {
  const table = Array.from({ length: a.length + 1 }, () => new Array<number>(b.length + 1).fill(0));
  for (let i = a.length - 1; i >= 0; i -= 1) {
    for (let j = b.length - 1; j >= 0; j -= 1) {
      table[i]![j] = a[i] === b[j] ? table[i + 1]![j + 1]! + 1 : Math.max(table[i + 1]![j]!, table[i]![j + 1]!);
    }
  }
  const pairs: [number, number][] = [];
  for (let i = 0, j = 0; i < a.length && j < b.length;) {
    if (a[i] === b[j]) pairs.push([i++, j++]);
    else if (table[i + 1]![j]! >= table[i]![j + 1]!) i += 1;
    else j += 1;
  }
  return pairs;
}

/** What was taken out and put in between each pair of things that stayed. */
function gaps<T>(a: readonly T[], b: readonly T[]): { gone: T[]; came: T[] }[] {
  const found: { gone: T[]; came: T[] }[] = [];
  let [i, j] = [0, 0];
  for (const [x, y] of [...common(a, b), [a.length, b.length] as [number, number]]) {
    if (x > i || y > j) found.push({ gone: a.slice(i, x), came: b.slice(j, y) });
    [i, j] = [x + 1, y + 1];
  }
  return found;
}

/** A word whole, accents included, or one sign or space: a mark never takes what stands beside the word that changed. */
const PARTS = /[\p{L}\p{M}\p{N}]+|[^\p{L}\p{M}\p{N}]/gu;

/** One paragraph made into another, word by word. */
function wordPieces(before: string, after: string): Piece[] {
  const [a, b] = [before.match(PARTS) ?? [], after.match(PARTS) ?? []];
  const pieces: Piece[] = [];
  const say = (text: string, mark: Piece['mark']): void => {
    const last = pieces.at(-1);
    if (last?.mark === mark) pieces.splice(-1, 1, { text: last.text + text, mark });
    else if (text) pieces.push({ text, mark });
  };
  let [i, j] = [0, 0];
  for (const [x, y] of [...common(a, b), [a.length, b.length] as [number, number]]) {
    say(a.slice(i, x).join(''), 'del');
    say(b.slice(j, y).join(''), 'add');
    say(b[y] ?? '', null);
    [i, j] = [x + 1, y + 1];
  }
  return pieces;
}

/** The paragraphs of a text, without the data at its top. */
function paragraphs(text: string | null): string[] {
  const body = (text ?? '').replace(/^---\n[\s\S]*?\n---\n?/, '');
  return body.split(/\n{2,}/).map((part) => part.trim()).filter(Boolean);
}

/** A paragraph as it reads, with no marks of Markdown, line by line. */
export const asRead = (text: string): string => text.split('\n').map(plainText).join('\n').trim() || text;

/** A paragraph made into another; with its marks when they are all that changed. When little of it stays, one is gone and the other came. */
function rewritten(before: string, after: string): Piece[][] {
  let [was, now] = [asRead(before), asRead(after)];
  if (was === now) [was, now] = [before, after];
  const pieces = wordPieces(was, now);
  const stays = pieces.reduce((sum, { text, mark }) => sum + (mark === null ? text.trim().length : 0), 0);
  return stays * 3 >= Math.max(was.length, now.length) ? [pieces] : [[{ text: was, mark: 'del' }], [{ text: now, mark: 'add' }]];
}

function changedPieces(before: readonly string[], after: readonly string[]): Piece[][] {
  return gaps(before, after).flatMap(({ gone, came }) => {
    const pairs = Math.min(gone.length, came.length);
    return [
      ...gone.slice(0, pairs).flatMap((text, at) => rewritten(text, came[at]!)),
      ...gone.slice(pairs).map((text): Piece[] => [{ text: asRead(text), mark: 'del' }]),
      ...came.slice(pairs).map((text): Piece[] => [{ text: asRead(text), mark: 'add' }]),
    ];
  });
}

/** «hoy, 9:12» or «domingo 13, 20:15»: when a change was made, as its detail says it. */
export function changeWhen(at: number, now: number): string {
  const { year, month, day } = calendarOf(at);
  const iso = [year, month + 1, day].map((part) => String(part).padStart(2, '0')).join('-');
  return `${dayTitle(iso, now).toLowerCase()}, ${clockOf(at).time}`;
}

/** The paragraph that stands before the first one that changed, to read the change by. */
function paragraphBefore(old: readonly string[], now: readonly string[]): Piece[][] {
  let same = 0;
  while (same < old.length && same < now.length && old[same] === now[same]) same += 1;
  return same > 0 ? [[{ text: asRead(now[same - 1]!), mark: null }]] : [];
}

const MARKS = { same: null, removed: 'del', added: 'add' } as const;

/** The data that says something else, each by its name: «Barca: roja verde». Of the one that has no name for her, only that it changed. */
function dataLines(data: readonly OutsidePassage[]): Piece[][] {
  const { field, otherField } = es.outsideFiles;
  const named = data.flatMap((passage): Piece[][] => {
    const label = fieldLabel(passage);
    if (label === null || label === otherField) return [];
    const said = passage.pieces.map(({ kind, text }) => ({ text, mark: MARKS[kind] }));
    return [[{ text: said.length > 0 ? fill(field, { label }) : label, mark: null }, ...said]];
  });
  return named.length > 0 || data.length === 0 ? named : [[{ text: otherField, mark: null }]];
}

export interface ChangeWords {
  readonly lines: readonly (readonly Piece[])[];
  /** Whether they are data, and not the words of a text. */
  readonly data: boolean;
}

/** What a change added and took out: its paragraphs, after the one that stands before them, or its data when they are the same. None for what is no text. */
export function changeWords({ decisions }: ChangeRow, { before, after, data }: CloudChangeDetail): ChangeWords | null {
  if (decisions.length > 0) return { lines: decisions.map((text) => [{ text, mark: 'add' }]), data: true };
  if (before === null && after === null) return null;
  const [old, now] = [paragraphs(before), paragraphs(after)];
  const changed = changedPieces(old, now);
  return changed.length > 0 ? { lines: [...paragraphBefore(old, now), ...changed], data: false } : { lines: dataLines(data), data: true };
}

export interface QuestionWords {
  readonly title: string;
  readonly why: string;
  /** The labels of the two answers, and of the two versions in «Ver diferencias». */
  readonly mine: string;
  readonly theirs: string;
  readonly here: string;
  readonly there: string;
}

/** Why it is asked, when neither version is this device's: both are told by their names. */
function betweenOthers(question: CloudQuestion, first: string, now: number): string {
  const words = copy.question;
  const named = (name: string | null): string => (name ? name : words.otherDevice);
  const device = named(question.device);
  if (question.kind !== 'deleted') return fill(words.bothOf, { first, device, when: whenWords(question.at, now) });
  const [gone, changed] = question.deletedHere ? [first, device] : [device, first];
  return fill(words.deletedOf, { first: gone, device: changed });
}

function whyAsked(question: CloudQuestion, now: number): string {
  const words = copy.question;
  if (question.mineDevice) return betweenOthers(question, question.mineDevice, now);
  const device = question.device ? fill(words.yourDevice, { device: question.device }) : words.otherDevice;
  if (question.kind !== 'deleted') return fill(words.both, { device, when: whenWords(question.at, now) });
  return deletedWhy(question, device, now);
}

/** Where and on which day it was deleted, and on which it was changed in the other place: a day nobody knows is left out. */
function deletedWhy({ deletedHere, mineAt, at }: CloudQuestion, device: string, now: number): string {
  // Zero is a day nobody wrote down, as no day at all is.
  const on = (seconds: number | null): string => (seconds ? ` ${nearDay(seconds, now)}` : '');
  if (deletedHere) return fill(copy.question.deletedHere, { device, gone: on(mineAt), changed: on(at) });
  return fill(copy.question.deletedThere, { device, gone: on(at), changed: on(mineAt) });
}

/** The names of two other devices. When both are called the same, each is told with when it changed it. */
function toldApart(question: CloudQuestion, now: number): readonly [string | null, string | null] {
  const { mineDevice, device } = question;
  if (!mineDevice || mineDevice !== device) return [mineDevice, device];
  const at = (when: number): string => `${mineDevice} (${whenWords(when, now)})`;
  return [at(question.mineAt ?? question.at), at(question.at)];
}

/** What a question of the copy says. */
export function questionWords(question: CloudQuestion, now: number): QuestionWords {
  const words = copy.question;
  const name = question.title ?? kindName(question.path);
  const asked = { deleted: words.deleted, whole: words.whole, passages: words.passages }[question.kind];
  const [first, second] = toldApart(question, now);
  const other = second ?? words.otherDevice;
  return {
    title: fill(asked, { name }),
    why: whyAsked(question, now),
    mine: first ? fill(words.mineOf, { device: first }) : words.mine,
    theirs: fill(words.theirs, { device: other }),
    here: first ? fill(words.there, { device: first }) : words.here,
    there: fill(words.there, { device: other }),
  };
}

export interface ArrivingLine {
  readonly name: string;
  readonly state: CloudArriving;
}

/** What «Traer mi espacio» lists as it comes: her voice and practice guide, then each tree, in the order they arrive. */
export function arrivingLines(progress: CloudProgress | null): readonly ArrivingLine[] {
  if (!progress) return [];
  const voice = progress.voice ? [{ name: copy.sends.voice, state: progress.voice }] : [];
  const trees = (progress.trees ?? []).map(({ name, state }) => ({ name: name || copy.bring.untitled, state }));
  return [...voice, ...trees];
}
