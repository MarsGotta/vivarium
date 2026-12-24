// What the phone shows of bringing a folder in. The phone copies the folder she picked in Files and reads its inventory itself;
// everything else is the Mac's engine, and the screens draw the Mac's own `Migration` as it sends it. This file turns those
// payloads into what «Traer un árbol» draws: the rows of «Lo que he encontrado», a group's items with the exact text the AI
// proposed, the button and the line under it. Pure, so Jest runs it without the phone.
import { es, fill } from '@ui/copy/es';
import type {
  BibleKind,
  ConflictTexts,
  FileDecision,
  GroupKind,
  Migration,
  MigrationConflict,
  MigrationGroup,
  MigrationItem,
  MigrationOffer,
  MigrationProblem,
  UnreadableFile,
} from '@engine/bindings';
import { draftNotes, fileCount } from '@ui/rules/bring-in';

import { bringIn as copy } from './bring-in-copy';
import type { Device } from './copy';

const desk = es.bringIn;

/** How the request for a folder's proposal stands on the Mac (`Asking`). */
export interface Asking {
  readonly running: boolean;
  readonly ended: string | null;
}

/** What the Mac answers a step of bringing a folder in (`BringInReply`). */
export type BringInReply =
  | { readonly type: 'offers'; readonly offers: readonly MigrationOffer[] }
  | { readonly type: 'view'; readonly migration: Migration; readonly asking: Asking }
  | { readonly type: 'started'; readonly repeated: boolean }
  | { readonly type: 'texts'; readonly texts: ConflictTexts }
  | { readonly type: 'applied'; readonly problem: MigrationProblem | null }
  | { readonly type: 'undone'; readonly kept: readonly string[] }
  | { readonly type: 'refused'; readonly reason: string; readonly detail: string };

export function parseReply(text: string): BringInReply {
  return JSON.parse(text) as BringInReply;
}

/** Why a file of the picked folder was not copied (`LeftWhy`). */
export type LeftWhy = 'tooBig' | 'notDownloaded' | 'sameName' | 'unreadable';

/** What a copy of a picked folder came to (`CopiedFolder`). */
export interface CopiedFolder {
  readonly folder: string;
  readonly copied: number;
  readonly left: readonly { readonly path: string; readonly why: LeftWhy }[];
}

/** The Mac's view of the folder, as the last step left it. */
export interface MacView {
  readonly migration: Migration;
  readonly asking: Asking;
}

/** Where the screen stands. */
export type Standing = 'pick' | 'copying' | 'waiting' | 'ready' | 'asking' | 'proposal' | 'applying' | 'interrupted' | 'done';

/** The view the screen draws: the Mac's when it answered, else what the phone read itself. */
export function viewOf(local: Migration | null, mac: MacView | null): Migration | null {
  return mac?.migration ?? local;
}

export function standingOf(local: Migration | null, mac: MacView | null, copying: boolean): Standing {
  if (copying) return 'copying';
  if (!mac) return local ? 'waiting' : 'pick';
  if (mac.asking.running) return 'asking';
  const stage = mac.migration.stage;
  return stage === 'ready' || stage === 'proposal' || stage === 'applying' || stage === 'interrupted' ? stage : 'done';
}

/** Whether «Lo que he encontrado» is drawn: not while the Mac converts the folder, nor after, when the report takes its place. */
export function listsFound(standing: Standing): boolean {
  return standing === 'waiting' || standing === 'ready' || standing === 'asking' || standing === 'proposal';
}

/** The final report, row by row: what was made, and each file that needs her hand, in the desktop's words. */
export function reportRows(view: Migration): { readonly key: string; readonly title: string; readonly meta: string }[] {
  const report = view.report;
  if (!report) return [];
  const numbers = [report.roots, report.branches, report.drafts, report.byHand.length];
  const figures = desk.reportLabels.map((label, at) => ({ key: label, title: label, meta: String(numbers[at] ?? 0) }));
  const files = report.byHand.map((file) => ({ key: file.path, title: file.path, meta: file.reason === 'archived' ? desk.handArchived : desk.handLeft }));
  const links = report.unresolvedLinks.map((link) => ({ key: link, title: link, meta: desk.linkUnresolved }));
  return [...figures, ...files, ...links];
}

/** Whether the screen asks the Mac again by itself: while the AI reads the folder, and while the Mac converts it. */
export function follows(standing: Standing): boolean {
  return standing === 'asking' || standing === 'applying';
}

// ---------------------------------------------------------------------------------------------------------------------
// «Lo que he encontrado»
// ---------------------------------------------------------------------------------------------------------------------

/** The glyph of each group, the desktop's and the board's. */
export const GROUP_ICONS: Readonly<Record<GroupKind, string>> = {
  characters: 'user',
  relationships: 'link-2',
  secrets: 'lock',
  branches: 'git-branch',
  bible: 'book-open',
  graph: 'map-pin',
  documents: 'file-text',
};

/** The glyphs of the inventory's four lines, as the desktop draws them. */
const INVENTORY_ICONS = ['book-marked', 'file-text', 'audio-lines', 'circle-alert'] as const;

/** One row of «Lo que he encontrado»: a group of the Mac's proposal, or, before one, a line of the inventory. */
export interface FoundRow {
  readonly key: string;
  readonly icon: string;
  readonly title: string;
  readonly detail: string;
  /** The ring before it: filled when the group is accepted, empty while it is not; none for a line of the inventory. */
  readonly mark: 'accepted' | 'open' | null;
  /** The group it opens, when it is one. */
  readonly group: GroupKind | null;
}

/** «12 → raíces», or how a discarded group stands. */
export function groupDetail(group: MigrationGroup): string {
  const count = String(group.items.length);
  if (group.decision === 'discarded') return fill(copy.discarded, { count });
  return fill(copy.becomes, { count, where: copy.where[group.kind] });
}

function groupRow(group: MigrationGroup): FoundRow {
  return {
    key: group.kind,
    icon: GROUP_ICONS[group.kind],
    title: group.label,
    detail: groupDetail(group),
    mark: group.decision === 'accepted' ? 'accepted' : 'open',
    group: group.kind,
  };
}

function inventoryRows(view: Migration): FoundRow[] {
  const { bible, manuscript, toneAndSkills, unrecognized } = view.inventory;
  const counts = [bible, manuscript, toneAndSkills, unrecognized.length];
  return desk.inventoryRows.map((title, at) => ({
    key: `inventory-${at}`,
    icon: INVENTORY_ICONS[at] ?? 'file-text',
    title,
    detail: fileCount(counts[at] ?? 0),
    mark: null,
    group: null,
  }));
}

/** The rows the engine gives: the proposal's groups once the Mac made one, the inventory before. Nothing else is drawn. */
export function foundRows(view: Migration): FoundRow[] {
  return view.groups.length > 0 ? view.groups.map(groupRow) : inventoryRows(view);
}

/** Every file the folder holds, as the inventory counts them: what «Traer» brings. */
export function fileTotal(view: Migration): number {
  const { bible, manuscript, toneAndSkills, unrecognized } = view.inventory;
  return bible + manuscript + toneAndSkills + unrecognized.length;
}

/** «Traer 12 archivos». */
export function bringLabel(view: Migration): string {
  const count = fileTotal(view);
  return count === 1 ? copy.bring.one : fill(copy.bring.many, { count: String(count) });
}

/** How many files still wait for her to say what happens to them: files that cannot be read and files in the way. */
export function undecided(view: Migration): number {
  return view.unreadable.filter((file) => file.decision === null).length + view.conflicts.filter((conflict) => conflict.choice === null).length;
}

/** Whether «Traer» may go, by the desktop's rule: every group decided and every file in question settled. */
export function canBring(view: Migration): boolean {
  const reviewed = view.groups.filter((group) => group.decision !== 'pending').length;
  return view.groups.length > 0 && reviewed === view.groups.length && undecided(view) === 0;
}

// ---------------------------------------------------------------------------------------------------------------------
// A group
// ---------------------------------------------------------------------------------------------------------------------

/** One line an item says, with its exact text: what the AI or the bible wrote is never reworded. */
export interface ItemLine {
  readonly label: string;
  readonly text: string;
}

/** One item of a group, as its row draws it. */
export interface ItemRow {
  readonly id: string;
  readonly name: string;
  /** The quiet word on the right: what it becomes, its level, or whether it stays a draft. */
  readonly meta: string;
  readonly lines: readonly ItemLine[];
  readonly kinds: readonly BibleKind[];
  readonly dated: boolean;
  readonly published: string | null;
  /** The label of a relationship, which a correction keeps. */
  readonly label: string | null;
}

function metaOf(item: MigrationItem): string {
  if (item.kind) return desk.kinds[item.kind];
  const level = item.fields.find((field) => field.kind === 'level');
  if (level) return level.value;
  return item.draft ? desk.draft : desk.firm;
}

export function itemRow(item: MigrationItem): ItemRow {
  return {
    id: item.id,
    name: item.name,
    meta: metaOf(item),
    lines: item.fields
      .filter((field) => field.kind !== 'level')
      .map((field) => ({ label: desk.fields[field.kind], text: field.kind === 'fromBible' ? `«${field.value}»` : field.value })),
    kinds: item.kinds,
    dated: item.dated,
    published: item.published,
    label: item.fields.find((field) => field.kind === 'label')?.value ?? null,
  };
}

/** «Personajes · 3», the title over a group's items. */
export function groupTitle(group: MigrationGroup): string {
  return `${group.label} · ${group.items.length}`;
}

/** Where the group comes from: the bible file the AI read, or the tree's own folders. */
export function groupSource(group: MigrationGroup): string {
  return group.source ? `${desk.extractedFrom} ${group.source} ${desk.byAi}` : desk.fromTheTree;
}

/** The notes under a group whose facts stay drafts, in the desktop's words. */
export function groupNotes(group: MigrationGroup): string[] {
  return draftNotes(group).map((note) => note.text);
}

export function groupOf(view: Migration, kind: GroupKind | null): MigrationGroup | null {
  return view.groups.find((group) => group.kind === kind) ?? null;
}

/** The kinds a sheet offers for an item, in the desktop's words. */
export function kindNames(kinds: readonly BibleKind[]): string[] {
  return kinds.map((kind) => desk.kinds[kind]);
}

// ---------------------------------------------------------------------------------------------------------------------
// Files in question
// ---------------------------------------------------------------------------------------------------------------------

export interface QuestionRow {
  readonly key: string;
  readonly title: string;
  readonly detail: string;
  readonly settled: boolean;
}

export function unreadableRow(file: UnreadableFile): QuestionRow {
  return {
    key: `file:${file.path}`,
    title: file.path,
    detail: file.decision ? desk.unreadable.settled[file.decision] : desk.unreadable.body,
    settled: file.decision !== null,
  };
}

export function conflictRow(conflict: MigrationConflict): QuestionRow {
  const chosen = conflict.choice === 'keep' ? desk.conflict.kept : desk.conflict.used;
  return {
    key: `conflict:${conflict.path}`,
    title: fill(desk.conflict.title[conflict.kind], { name: conflict.name }),
    detail: conflict.choice ? chosen : `${conflict.path} ${desk.conflict.body}`,
    settled: conflict.choice !== null,
  };
}

/** What a sheet offers for a file that cannot be read, and the decision each option is. */
export function fileOptions(file: UnreadableFile): { readonly label: string; readonly decision: FileDecision | null }[] {
  const options: { label: string; decision: FileDecision | null }[] = [{ label: desk.unreadable.archive, decision: 'archive' }];
  if (file.transcript) options.push({ label: desk.unreadable.canon, decision: 'canon' });
  options.push({ label: desk.unreadable.skip, decision: 'skip' });
  if (file.decision) options.push({ label: desk.unreadable.change, decision: null });
  return options;
}

// ---------------------------------------------------------------------------------------------------------------------
// The line under the list, and the copy
// ---------------------------------------------------------------------------------------------------------------------

/** What the screen says of the proposal while it is asked, or why it did not come. */
export function askLine(asking: Asking): string | null {
  if (asking.running) return desk.asking;
  const ended = asking.ended;
  if (ended === null || ended === 'done') return null;
  // The Mac says how the run ended, not which of the two it was.
  return ended === 'missing' || ended === 'outdated' || ended === 'signedOut' ? fill(desk.askFailed[ended], { agent: copy.agent }) : desk.askFailed.other;
}

/** «3 de 12 archivos», and how far that is, while the Mac converts. */
export function applyingLine(view: Migration): { readonly count: string; readonly percent: number } {
  const percent = view.total > 0 ? Math.round((view.done / view.total) * 100) : 0;
  return { count: fill(desk.applyingCount, { done: String(view.done), total: String(view.total) }), percent };
}

export function stoppedLine(view: Migration): string {
  return fill(desk.stoppedBody, { done: String(view.done), total: String(view.total) });
}

/** The final report's figures, in the desktop's words: «6 raíces», «7 ramas»… */
export function reportLines(view: Migration): string[] {
  const report = view.report;
  if (!report) return [];
  const numbers = [report.roots, report.branches, report.drafts, report.byHand.length];
  return desk.reportLabels.map((label, at) => `${numbers[at] ?? 0} ${label}`);
}

export function reportTitle(view: Migration): string {
  return fill(desk.reportTitle, { title: view.title });
}

export function problemLine(problem: MigrationProblem | null): string | null {
  return problem ? desk.problems[problem] : null;
}

/** «3 de 12 archivos» while the copy runs. */
export function copyingLine(progress: { readonly done: number; readonly total: number } | null): string {
  return progress ? fill(copy.copied, { done: String(progress.done), total: String(progress.total) }) : copy.copying;
}

/** What stayed out of the copy, in one quiet line; none when everything was copied. */
export function leftLine(copied: CopiedFolder): string | null {
  if (copied.left.length === 0) return null;
  const list = copied.left.map((left) => `${left.path} (${copy.why[left.why]})`).join(', ');
  return copied.left.length === 1 ? fill(copy.left.one, { list }) : fill(copy.left.many, { count: String(copied.left.length), list });
}

const GB = 1e9;
const NUMBERS = new Intl.NumberFormat('es-ES', { maximumFractionDigits: 2 });

/** What a folder weighs, as Files writes it: «1,07 GB», «640 MB». */
function weight(bytes: number): string {
  return bytes >= GB ? `${NUMBERS.format(bytes / GB)} GB` : `${NUMBERS.format(Math.ceil(bytes / 1e6))} MB`;
}

/** Why a copy failed, from what the engine said: the bridge's error keeps it inside, not in its message. */
export function copyFailure(error: unknown): string {
  const { tag, inner } = (error ?? {}) as { readonly tag?: unknown; readonly inner?: Record<string, unknown> };
  if (tag === 'FolderTooBig' && inner) {
    const [bytes, mostBytes, files, mostFiles] = [inner.bytes, inner.mostBytes, inner.files, inner.mostFiles].map(Number);
    return bytes > mostBytes
      ? fill(copy.tooHeavy, { size: weight(bytes), limit: weight(mostBytes) })
      : fill(copy.tooManyFiles, { count: NUMBERS.format(files), limit: NUMBERS.format(mostFiles) });
  }
  return /not a folder to bring in/.test(`${String(error)} ${String(inner?.detail)}`) ? copy.notAFolder : copy.copyFailed;
}

/** Where the picked folder lives, as Files names it: «iCloud Drive › tidewater», «En mi iPhone › tidewater». */
export function shownAs(path: string, device: Device): string {
  const parts = path.split('/').filter(Boolean);
  const name = parts[parts.length - 1] ?? '';
  if (path.includes('/Mobile Documents/')) return `${copy.iCloud} › ${name}`;
  if (path.includes('/File Provider Storage/') || path.includes('/Containers/Shared/AppGroup/')) return `${fill(copy.onMy, { device })} › ${name}`;
  return name;
}

/** The path the picker's URI names. */
export function pathOfUri(uri: string): string {
  return decodeURIComponent(uri.replace(/^file:\/\//, '').replace(/\/$/, ''));
}
