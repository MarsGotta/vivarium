import type { WorkDocument } from '../../engine/bindings';
import type { MetricsStore } from '../../state/metrics.store';
import type { WorkStore } from '../../state/work.store';
import type { WorkspaceViews } from '../../state/workspace-views';

/** The icons of the work's documents in the lateral. */
export const DOCUMENT_ICONS = { zeed: 'sprout', tone: 'audio-lines', outline: 'list-ordered', whereWeAre: 'map-pin' } as const;

/** The work's document of that kind, when its file exists. */
export function documentOf(store: WorkStore, kind: WorkDocument['kind']): WorkDocument | null {
  return store.work()?.documents.find((document) => document.kind === kind) ?? null;
}

/** Whether a view of the work stands in the centre, whichever it is. */
export function viewOpen(views: WorkspaceViews, metrics: MetricsStore): boolean {
  return views.mapOpen() || views.timelineOpen() || views.canonOpen() || views.knowledgeOpen() || views.calendarOpen() || metrics.view() !== null;
}

/** Whether a document of the work is the place the author is in: it is open in the editor, with no view, page or root over it. */
export function isDocumentCurrent(store: WorkStore, views: WorkspaceViews, metrics: MetricsStore, document: WorkDocument): boolean {
  const roots = store.roots;
  return !roots.notebookOpen() && !roots.view() && store.current()?.id === document.id && !viewOpen(views, metrics) && !views.centreTaken();
}

/** The modes of the lateral. */
export type LateralMode = 'ramas' | 'raices' | 'cuaderno';

/** The mode a view of the work belongs to, when one stands in the centre. */
function modeOfView(views: WorkspaceViews, metrics: MetricsStore): LateralMode | null {
  if (views.mapOpen() || views.timelineOpen() || views.canonOpen() || views.knowledgeOpen()) return 'raices';
  return views.calendarOpen() || metrics.view() !== null ? 'cuaderno' : null;
}

/** The mode a document of the work belongs to: the world's in Raíces, where we are in Cuaderno, the rest with the branches. */
function modeOfDocument(kind: WorkDocument['kind'] | null): LateralMode {
  if (kind === 'zeed' || kind === 'tone') return 'raices';
  return kind === 'whereWeAre' ? 'cuaderno' : 'ramas';
}

/** The mode of the place the author is in: the lateral follows them when they go somewhere, and leaves them be otherwise. */
export function modeOfPlace(store: WorkStore, views: WorkspaceViews, metrics: MetricsStore): LateralMode {
  const inView = modeOfView(views, metrics);
  if (inView) return inView;
  const roots = store.roots;
  if (roots.notebookOpen()) return 'cuaderno';
  if (roots.view() || roots.draft()) return 'raices';
  const id = store.current()?.id;
  return modeOfDocument(store.work()?.documents.find((document) => document.id === id)?.kind ?? null);
}
