import type { ViewKind, WorkDocument } from '../../engine/bindings';
import type { ViewName } from '../../rules/history';
import type { MetricsStore } from '../../state/metrics.store';
import type { WorkStore } from '../../state/work.store';
import type { WorkspaceViews } from '../../state/workspace-views';

/** The icons of the work's documents in the lateral. */
export const DOCUMENT_ICONS = { zeed: 'sprout', tone: 'audio-lines', outline: 'list-ordered', whereWeAre: 'map-pin' } as const;

/** The pages of the Árbol, in the order the lateral lists them. */
export const TREE_PAGES = ['zeed', 'tone', 'outline', 'whereWeAre'] as const;

/** The work's document of that kind, when its file exists. */
export function documentOf(store: WorkStore, kind: WorkDocument['kind']): WorkDocument | null {
  return store.work()?.documents.find((document) => document.kind === kind) ?? null;
}

/** Whether a view of the work stands in the centre, whichever it is. */
export function viewOpen(views: WorkspaceViews, metrics: MetricsStore): boolean {
  return views.mapOpen() || views.timelineOpen() || views.canonOpen() || views.knowledgeOpen() || views.calendarOpen() || views.searchOpen() || metrics.view() !== null;
}

/** Whether a document of the work is the place the author is in: it is open in the editor, with no view, page or root over it. */
export function isDocumentCurrent(store: WorkStore, views: WorkspaceViews, metrics: MetricsStore, document: WorkDocument): boolean {
  const roots = store.roots;
  return !roots.notebookOpen() && !roots.templates() && !roots.view() && store.current()?.id === document.id && !viewOpen(views, metrics) && !views.centreTaken();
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
export function viewOnScreen(views: WorkspaceViews): ViewKind | null {
  if (views.timelineOpen()) return 'chronology';
  if (views.knowledgeOpen()) return 'discoveries';
  if (views.canonOpen()) return 'material';
  return views.calendarOpen() ? 'calendar' : null;
}

/**
 * The tab of the place the author is in: the lateral follows them when they go somewhere, and leaves them be otherwise. The
 * pages of the Árbol and its views, the map and the metrics are at hand in every tab, so opening one leaves the tab as it was.
 */
export function modeOfPlace(store: WorkStore, views: WorkspaceViews, metrics: MetricsStore): LateralMode | null {
  if (viewOpen(views, metrics)) return null;
  const roots = store.roots;
  if (roots.notebookOpen()) return 'cuaderno';
  if (roots.view() || roots.draft() || roots.templates()) return 'raices';
  const id = store.current()?.id;
  return store.work()?.documents.some((document) => document.id === id) ? null : 'ramas';
}
