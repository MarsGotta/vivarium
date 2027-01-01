import type { ViewKind, WorkDocument } from '../../../engine/bindings';
import type { ViewName } from '../../../rules/shell/history';
import type { RootStore } from '../../../state/roots/root.store';
import type { OpenWorkStore } from '../../../state/tree/open-work.store';
import type { EditorSessionStore } from '../../../state/writing/editor-session.store';
import type { WorkStore } from '../../../state/writing/work.store';
import type { CentreStore } from '../../../state/shell/centre.store';

/** The icons of the work's documents in the lateral. */
export const DOCUMENT_ICONS = { zeed: 'sprout', tone: 'audio-lines', outline: 'list-ordered', whereWeAre: 'map-pin' } as const;

/** The pages of the Árbol, in the order the lateral lists them. */
export const TREE_PAGES = ['zeed', 'tone', 'outline', 'whereWeAre'] as const;

/** The work's document of that kind, when its file exists. */
export function documentOf(openWork: OpenWorkStore, kind: WorkDocument['kind']): WorkDocument | null {
  return openWork.work()?.documents.find((document) => document.kind === kind) ?? null;
}

/** Whether a view of the work stands in the centre; the chat and «Ajustes del árbol» leave the lateral's tab as it was. */
export function viewOpen(centre: CentreStore): boolean {
  const view = centre.view();
  return view !== null && view !== 'chat' && view !== 'tree-settings';
}

/** The tabs of the lateral. */
export type LateralMode = 'ramas' | 'raices' | 'cuaderno';

/** Where each view of «Vistas» stands in the centre. */
export const PLACE_OF_VIEW: Readonly<Record<ViewKind, ViewName>> = {
  chronology: 'timeline',
  discoveries: 'knowledge',
  material: 'canon',
  calendar: 'calendar',
};

/** The view of «Vistas» on screen, if one is. */
export function viewOnScreen(centre: CentreStore): ViewKind | null {
  const kinds = Object.keys(PLACE_OF_VIEW) as ViewKind[];
  return kinds.find((kind) => PLACE_OF_VIEW[kind] === centre.view()) ?? null;
}

/** The open work and what stands in front of it. */
interface Work {
  readonly openWork: OpenWorkStore;
  readonly going: WorkStore;
  readonly session: EditorSessionStore;
}

/**
 * The tab of the place the author is in: the lateral follows them when they go somewhere, and leaves them be otherwise. The
 * pages of the Árbol and its views, the map and the metrics are at hand in every tab, so opening one leaves the tab as it was.
 */
export function modeOfPlace(work: Work, roots: RootStore, centre: CentreStore): LateralMode | null {
  const coming = modeOfComing(work, roots);
  if (coming !== undefined) return coming;
  if (viewOpen(centre)) return null;
  if (roots.notebookOpen()) return 'cuaderno';
  if (roots.view() || roots.draft() || roots.templates()) return 'raices';
  return modeOfText(work, work.session.current()?.id);
}

/**
 * The tab of the place she asked for and that is still being read, or undefined when nothing is on its way. She is going there from
 * the moment she asks, so the tab she chooses meanwhile stays when it arrives. The open root read again is no new place.
 */
function modeOfComing(work: Work, roots: RootStore): LateralMode | null | undefined {
  const part = work.going.openingPart();
  if (part !== null) return modeOfText(work, part);
  if (work.going.openingNote()) return 'cuaderno';
  const root = roots.opening();
  return root !== null && root !== roots.view()?.summary.id ? 'raices' : undefined;
}

/** A document of the work is at hand in every tab: its text leaves the tab as it was. */
function modeOfText({ openWork }: Work, id: string | undefined): LateralMode | null {
  return openWork.work()?.documents.some((document) => document.id === id) ? null : 'ramas';
}
