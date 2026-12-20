// Plain TypeScript, no framework: what the library lists of its works.
import { agree, es, fill } from '../copy/es';
import type { Followed, TreeTurn, WorkSummary } from '../engine/bindings';

/** The name of the folder a path ends in: «lia-montero» for `/Users/lia/Documentos/lia-montero`. */
export function folderName(path: string): string {
  return path.split('/').filter(Boolean).pop() ?? path;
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

/** «Sigues en 8 · Aida (III)», or «Sigues en «Una incómoda verdad»» for a branch known by its own title. */
export function followingLine(followed: Followed): string {
  const copy = es.library;
  return followed.title && !followed.numbered
    ? fill(copy.followingTitled, { title: followed.title })
    : fill(copy.following, { where: followed.short });
}

/**
 * The way back in: «Seguir en la parte (III)» for a branch its type numbers, «Seguir en «Una incómoda verdad»» for
 * one known by its title. Its title keeps the author's capitals, always between guillemets.
 */
export function resumeLabel(followed: Followed | null): string {
  const copy = es.library;
  if (!followed) return copy.resumeBare;
  if (followed.numbered) {
    const where = followed.title ? `${followed.numbered} «${followed.title}»` : followed.numbered;
    return fill(agree(copy.resumeAt, followed.gender), { where });
  }
  return followed.title ? fill(copy.resumeTitled, { title: followed.title }) : fill(copy.resumeIn, { where: followed.short });
}
