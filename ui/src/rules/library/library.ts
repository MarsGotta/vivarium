// Plain TypeScript, no framework: what the library lists of its works.
import { es, fill } from '../../copy/es';
import type { FolderHolds, LibraryOrder, TreeDraft, TreeState, TreeTurn, WorkSummary } from '../../engine/bindings';
import { nearDay, shortWeekday, shortDay } from '../dates';
import { calendarOf, daysBefore } from '../time';

/** The name of the folder a path ends in: «lia-montero» for `/Users/lia/Documentos/lia-montero`. */
export function folderName(path: string): string {
  return path.split('/').filter(Boolean).pop() ?? path;
}

/** A folder as said from her home: «~/Documentos/Lía Montero». */
export function fromHome(path: string): string {
  return path.replace(/^\/Users\/[^/]+(?=\/|$)/, '~');
}

/**
 * The line above the reply of a turn that changed the seed or proposed roots: «Semilla actualizada · 2 raíces
 * propuestas». A turn that changed nothing has no line.
 */
export function turnActivity(turn: Pick<TreeTurn, 'changed' | 'rootsProposed'>): string | null {
  const copy = es.newTree.activity;
  const parts: string[] = [];
  if (turn.changed.length > 0) parts.push(copy.seed);
  if (turn.rootsProposed > 0) {
    parts.push(fill(turn.rootsProposed === 1 ? copy.roots.one : copy.roots.many, { count: String(turn.rootsProposed) }));
  }
  return parts.length > 0 ? parts.join(' · ') : null;
}

/**
 * The tree in progress: the one the author was last in during this session and, across launches, the one where she wrote last,
 * by the time of the last saves of its files (an index cache is rewritten by anything that reads a tree, so opening one or a
 * bring-in indexing another is no writing). Only when no tree says when she wrote, the one she opened last in Vivarium.
 * A tree whose folder is lost is never it.
 */
export function treeInProgress(works: readonly WorkSummary[], lastOpened: string | null): WorkSummary | null {
  const followed = works.filter((work) => !work.missing && work.followed);
  const opened = followed.find((work) => work.id === lastOpened);
  if (opened) return opened;
  const latest = (key: (work: WorkSummary) => number): WorkSummary | null =>
    followed.reduce<WorkSummary | null>((best, work) => (key(work) > (best ? key(best) : -1) ? work : best), null);
  const wrote = latest((work) => work.followed?.at ?? 0);
  if ((wrote?.followed?.at ?? 0) > 0) return wrote;
  const visited = latest((work) => work.openedAt ?? -1);
  return visited?.openedAt != null ? visited : wrote;
}

/** About two lines of «Dónde estamos» on the large card; a longer one ends at a word with «…». */
const STATE_MAX = 190;

/** What the large card quotes of «Dónde estamos»: at most about two lines, cut at a word and never inside brackets or quotes. */
export function cardState(text: string): string {
  const flat = text.replace(/\s+/g, ' ').trim();
  if (flat.length <= STATE_MAX) return flat;
  let cut = flat.lastIndexOf(' ', STATE_MAX);
  if (cut <= 0) cut = STATE_MAX;
  const open = Math.max(flat.lastIndexOf('(', cut), flat.lastIndexOf('«', cut));
  if (open > 0 && open > Math.max(flat.lastIndexOf(')', cut), flat.lastIndexOf('»', cut))) cut = open;
  return `${flat.slice(0, cut).replace(/[\s,;:.]+$/, '')}…`;
}

/** The states a tree can be at, as the menu lists them. */
export const TREE_STATES: readonly TreeState[] = ['idea', 'writing', 'reviewing', 'paused', 'finished'];

/** The order of the groups when the library is ordered by state. */
const GROUPED: readonly TreeState[] = ['writing', 'reviewing', 'idea', 'paused', 'finished'];

/** What a tree is at. One that says nothing is an idea. */
export function stateOf(work: Pick<WorkSummary, 'state'>): TreeState {
  return work.state ?? 'idea';
}

/** When a tree was last used: opened here, or written wherever it was. */
function usedAt(work: WorkSummary): number {
  return Math.max(work.openedAt ?? 0, work.followed?.at ?? 0);
}

const byName = (a: WorkSummary, b: WorkSummary): number => a.title.localeCompare(b.title, 'es', { numeric: true });

/** The trees in the order the author chose. Trees used at the same time keep the order of their names. */
export function inOrder(works: readonly WorkSummary[], order: LibraryOrder): WorkSummary[] {
  return [...works].sort((a, b) => (order === 'name' ? 0 : usedAt(b) - usedAt(a)) || byName(a, b));
}

export interface StateGroup {
  readonly state: TreeState;
  readonly works: readonly WorkSummary[];
}

/** The trees by what they are at. A state with no trees has no group, and neither has a tree whose folder is lost. */
export function byState(works: readonly WorkSummary[]): StateGroup[] {
  const found = inOrder(works.filter((work) => !work.missing), 'recent');
  return GROUPED.map((state) => ({ state, works: found.filter((work) => stateOf(work) === state) })).filter((group) => group.works.length > 0);
}

/** «Narrativa larga · Serie · 9 episodios»; without its form in a small card, «Texto breve · 4 textos», and in a tree with nothing yet, «Narrativa larga · Sin capítulos todavía». */
export function treeLine(work: WorkSummary, withForm: boolean): string {
  const branches = work.outline ?? (work.branches ? fill(es.library.noBranches, { branches: work.branches }) : null);
  return [work.kitName, withForm && work.outline ? work.formName : null, branches].filter(Boolean).join(' · ');
}

/** «Nuevo árbol · la conversación quedó a medias ayer.»: what a conversation left for later says, with its day when it has one. */
export function draftSaid({ saved }: Pick<TreeDraft, 'saved'>, now: number): string {
  if (!saved) return es.library.draft;
  return fill(es.library.draftSince, { when: nearDay(Date.parse(`${saved}T12:00:00`) / 1000, now) });
}

/** «Sigues en 8 · Nora (III)», or in its Zeed when it has no branches yet. */
export function followingLine(work: Pick<WorkSummary, 'followed' | 'outline'>): string | null {
  if (work.followed) return fill(es.library.following, { where: work.followed.short });
  return work.outline ? null : es.library.followingZeed;
}

/** The way back in: «Seguir en 8 (III)», with the number of what is around the branch and without its name, or «Seguir en Gaviota». */
export function resumeLabel(followed: WorkSummary['followed']): string {
  if (!followed) return es.library.resumeBare;
  const where = followed.numbered ? followed.short.replace(/ · .*(?= \([^()]*\)$)/u, '') : followed.short;
  return fill(es.library.resumeIn, { where });
}

/** How long ago a day still says its weekday. */
const A_FORTNIGHT = 14;

/** «Abierto hoy», «Abierto sáb 12 dic», «Abierto 21 nov»; nothing for a tree nobody has opened here. */
export function openedLine(at: number | null, now: number): string | null {
  if (at === null) return null;
  const ago = daysBefore(at, now);
  const { year, month, day } = calendarOf(at);
  const iso = `${String(year)}-${String(month + 1).padStart(2, '0')}-${String(day).padStart(2, '0')}`;
  const said = ago === 0 ? es.library.today : ago < A_FORTNIGHT ? shortWeekday(iso) : shortDay(iso);
  return fill(es.library.opened, { day: said });
}

/** «Archivado el 2 dic»; nothing when the file does not say the day. */
export function archivedLine(work: Pick<WorkSummary, 'archivedOn'>): string {
  return work.archivedOn ? fill(es.library.archivedOn, { day: shortDay(work.archivedOn) }) : '';
}

/** What goes to the Trash with a tree: «9 episodios», «su Semilla». */
export function treeHolds(work: Pick<WorkSummary, 'outline'>): string {
  return work.outline ?? es.library.removal.zeed;
}

function counted(copy: { readonly one: string; readonly many: string }, n: number): string {
  return n === 1 ? copy.one : fill(copy.many, { n: String(n) });
}

function capital(text: string): string {
  return text.charAt(0).toLocaleUpperCase('es') + text.slice(1);
}

/** «Semilla, 4 raíces y 2 partes». */
function listed(items: readonly string[]): string {
  return items.length < 2 ? items.join('') : `${items.slice(0, -1).join(', ')}${es.library.add.and}${items.at(-1) ?? ''}`;
}

/** What a folder holds, in one line: «Biblia, manuscrito y tono · 23 archivos», «Semilla, 4 raíces y 2 partes», «6 archivos sueltos». */
export function folderLine(holds: FolderHolds): string {
  const copy = es.library.add;
  const parts = [holds.bible ? copy.bible : '', holds.manuscript ? copy.manuscript : '', holds.tone ? copy.tone : ''].filter(Boolean);
  if (parts.length > 0) return `${capital(listed(parts))} · ${counted(copy.files, holds.files)}`;
  const tree = [holds.zeed ? copy.zeed : '', holds.roots > 0 ? counted(copy.roots, holds.roots) : '', holds.texts ?? ''].filter(Boolean);
  return tree.length > 0 ? listed(tree) : counted(copy.loose, holds.files);
}

/** «En tu espacio de autoría hay 3 carpetas que no están en la Biblioteca.» */
export function foundLine(n: number): string {
  return counted(es.library.add.found, n);
}
