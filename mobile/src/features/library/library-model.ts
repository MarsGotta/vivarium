// Biblioteca: her trees as the Mac's library has them, by the desktop's own rules (`ui/src/rules/library`), from the same payloads.
import type { FolderOffer, LibraryOrder } from '@engine/bindings';
import { byState, inOrder, type StateGroup } from '@ui/rules/library/library';

import type { TypeInfo, WorkSummary, WorkView } from '../../platform/payload';
import { liveTrees, treeInProgress } from '../../space/trees';

export interface Shelf {
  /** «Seguir escribiendo»: the iPad's large card, only while the last used come first. */
  readonly featured: WorkSummary | null;
  /** The trees by what they are at, when she orders by state; else empty. */
  readonly groups: readonly StateGroup[];
  /** The trees in her order, without the one that stands apart. */
  readonly trees: readonly WorkSummary[];
  /** The ones put away, the last one first. */
  readonly archived: readonly WorkSummary[];
}

/** What the library draws in her order. `apart` says whether the tree in progress has a place of its own, as on the iPad. */
export function shelfOf(works: readonly WorkSummary[], order: LibraryOrder, apart: boolean): Shelf {
  const live = liveTrees(works);
  const featured = apart && order === 'recent' ? treeInProgress(live) : null;
  const byGroups = order === 'state';
  return {
    featured,
    groups: byGroups ? byState(live) : [],
    trees: byGroups ? [] : inOrder(live.filter((work) => work.id !== featured?.id), order),
    archived: works.filter((work) => !work.missing && work.archived).sort((a, b) => (b.archivedOn ?? '').localeCompare(a.archivedOn ?? '')),
  };
}

/**
 * The folders «Añadir árbol» lists on this device. A tree of the space is in the phone's library already, and a folder of texts
 * that only the plan of the whole space brings in has its screen on the Mac.
 */
export function offered(offers: readonly FolderOffer[]): FolderOffer[] {
  return offers.filter((offer) => (offer.can === 'import' && offer.whole) || offer.can === 'unknown');
}

/**
 * The unit the tree publishes, as the Mac names it: the first publishable type the kit numbers, or else the first
 * publishable one («partes» of a serial, «textos» of a collection).
 */
export function unitOf(view: Pick<WorkView, 'types'>): TypeInfo | null {
  const publishable = view.types.filter((kind) => kind.publishable);
  return publishable.find((kind) => kind.numbering !== 'none') ?? publishable[0] ?? null;
}

/** How many units the tree has and how many of them are done: the firm ones. */
export function unitCounts(view: WorkView): { done: number; total: number } {
  const unit = unitOf(view);
  const units = view.nodes.filter((node) => node.level.id === unit?.id);
  return { done: units.filter((node) => node.firm).length, total: units.length };
}
