// The Árbol: the four pages that say what the work is and where it stands. They head Ramas on the iPhone and stay fixed over the tabs
// of the iPad's sidebar, so that none of them has to be looked for.
import { es } from '@ui/copy/es';
import type { WorkView } from '@engine/bindings';

import { sync, treePages as words } from '../../copy/copy';
import { unitCounts } from '../library/library-model';
import type { Waits } from './ramas';

export type TreePageKind = 'zeed' | 'tone' | 'outline' | 'whereWeAre';

export const TREE_PAGES: readonly TreePageKind[] = ['zeed', 'tone', 'outline', 'whereWeAre'];

const ICONS: Readonly<Record<TreePageKind, string>> = { zeed: 'sprout', tone: 'audio-lines', outline: 'list-ordered', whereWeAre: 'map-pin' };

export interface TreePage {
  readonly kind: TreePageKind;
  readonly name: string;
  readonly icon: string;
  /** «17 de 41» beside the Escaleta, «hoy» beside Dónde estamos, or «Hay que elegir» when it waits for her. */
  readonly meta: string | null;
  /** Both devices changed it, and it waits for her choice. */
  readonly waits: boolean;
}

/** How many of the parts are published, «17 de 41», or nothing for a work with none yet. */
function progress(view: WorkView): string | null {
  const { done, total } = unitCounts(view);
  return total > 0 ? `${done} de ${total}` : null;
}

function metaOf(kind: TreePageKind, view: WorkView): string | null {
  if (kind === 'outline') return progress(view);
  return kind === 'whereWeAre' ? words.today : null;
}

/** The pages of the work's Árbol, in their fixed order: the documents it has, and Dónde estamos, which the engine makes of the work. */
export function treePages(view: WorkView, waits: Waits): TreePage[] {
  return TREE_PAGES.flatMap((kind) => {
    const document = view.documents.find((item) => item.kind === kind);
    if (!document && kind !== 'whereWeAre') return [];
    const waiting = document !== undefined && waits(document.id);
    const name = kind === 'whereWeAre' ? es.documents.whereWeAre : (document?.name ?? es.documents[kind]);
    return [{ kind, name, icon: ICONS[kind], meta: waiting ? sync.mark : metaOf(kind, view), waits: waiting }];
  });
}
