// Biblioteca: one card for each tree of the space, drawn from the same payloads the Mac's library gets.
import type { BranchNode, Resume, TypeInfo, WorkSummary, WorkView } from './payload';

/**
 * The tree in progress: the one where she wrote last, by the time of the last save of its files; the last one listed when
 * two were saved in the same second (a space just put on the device); else the first.
 */
export function treeInProgress(works: readonly WorkSummary[]): WorkSummary | null {
  const followed = works.filter((work) => !work.missing && work.followed);
  const latest = followed.reduce<WorkSummary | null>(
    (best, work) => ((work.followed?.at ?? 0) >= (best?.followed?.at ?? -1) ? work : best),
    null,
  );
  return latest ?? works.find((work) => !work.missing) ?? null;
}

export interface LibraryCard {
  readonly id: string;
  /** The letter on the cover. */
  readonly initial: string;
  /** Which of the four thread tones the cover takes, 0 to 3. */
  readonly tone: 0 | 1 | 2 | 3;
  readonly title: string;
  /** «Narrativa larga · Serie por entregas». */
  readonly kind: string;
  /** «Episodio 4 de 9 · 17 de 41 partes publicadas», or nothing when the tree has nothing publishable. */
  readonly progress: string;
  readonly published: number;
  readonly total: number;
  /** The tree in progress, drawn with a moss ring. */
  readonly current: boolean;
}

/** The covers take the tones in the order the boards draw them: the second thread, the third, the first, the fourth. */
const TONES = [1, 2, 0, 3] as const;

/**
 * The unit the tree publishes, as the Mac names it: the first publishable type the kit numbers, or else the first
 * publishable one («partes» of a serial, «textos» of a collection).
 */
export function unitOf(view: Pick<WorkView, 'types'>): TypeInfo | null {
  const publishable = view.types.filter((kind) => kind.publishable);
  return publishable.find((kind) => kind.numbering !== 'none') ?? publishable[0] ?? null;
}

/** How many units the tree has and how many of them are published. */
export function unitCounts(view: WorkView): { done: number; total: number } {
  const unit = unitOf(view);
  const units = view.nodes.filter((node) => node.level.id === unit?.id);
  return { done: units.filter((node) => node.status === 'published').length, total: units.length };
}

/** «Episodio 4 de 9»: where the branch she follows sits among the outermost branches of its type. */
export function position(view: WorkView, resume: Resume | null): string | null {
  const follow = resume?.follow;
  if (!follow) return null;
  const byId = new Map(view.nodes.map((node) => [node.id, node] as const));
  let node: BranchNode | undefined = byId.get(follow.branchId);
  while (node && node.parentId !== null) node = byId.get(node.parentId);
  if (!node) return null;
  const siblings = view.nodes.filter((other) => other.depth === 0 && other.level.id === node?.level.id);
  const at = siblings.findIndex((other) => other.id === node?.id);
  return at === -1 ? null : `${node.level.label} ${at + 1} de ${siblings.length}`;
}

/** The participle that agrees with the unit: «publicadas» of parts, «publicados» of stories. */
function publishedWord(unit: TypeInfo): string {
  return unit.gender === 'feminine' ? 'publicadas' : 'publicados';
}

/** «17 de 41 partes publicadas». */
export function publishedLine(done: number, total: number, unit: TypeInfo): string {
  return `${done} de ${total} ${unit.plural} ${publishedWord(unit)}`;
}

export function libraryCards(
  works: readonly WorkSummary[],
  views: Readonly<Record<string, WorkView | undefined>>,
  resumes: Readonly<Record<string, Resume | undefined>>,
): LibraryCard[] {
  const live = works.filter((work) => !work.missing);
  const current = treeInProgress(live)?.id ?? null;
  return live.map((work, index) => {
    const view = views[work.id];
    const unit = view ? unitOf(view) : null;
    const { done, total } = view ? unitCounts(view) : { done: 0, total: 0 };
    const where = view ? position(view, resumes[work.id] ?? null) : null;
    const progress = [where, unit && total > 0 ? publishedLine(done, total, unit) : null].filter(Boolean).join(' · ');
    return {
      id: work.id,
      initial: (work.title.trim()[0] ?? '?').toLocaleUpperCase('es'),
      tone: TONES[index % TONES.length] ?? 0,
      title: work.title,
      kind: [work.kitName, work.formName].filter(Boolean).join(' · '),
      progress,
      published: done,
      total,
      current: work.id === current,
    };
  });
}
