// Plain TypeScript, no framework: what «Vistas» lists in the Árbol and what its one notice says. The phone says the same.
import { es, fill } from '../../copy/es';
import type { ViewKind, ViewNews } from '../../engine/bindings';

/** The icon of each view, as PropLateral draws them. */
export const VIEW_ICONS: Readonly<Record<ViewKind, string>> = {
  chronology: 'milestone',
  discoveries: 'key-round',
  material: 'tv',
  calendar: 'calendar-days',
};

/** What a view is called; the material's name is the work's own. */
export function viewName(kind: ViewKind, materialName: string): string {
  const names: Readonly<Record<ViewKind, string>> = {
    chronology: es.timeline.title,
    discoveries: es.navigator.whoKnows,
    material: materialName,
    calendar: es.navigator.deliveries,
  };
  return names[kind];
}

/** The rows under the line: all that have something to show while it stands open; folded, only the one on screen. */
export function viewRows(shown: readonly ViewKind[], open: boolean, current: ViewKind | null): readonly ViewKind[] {
  return shown.filter((kind) => open || kind === current);
}

/** «Ya tienes Cronología: «Glicinia» tiene fecha». */
export function viewNewsWords(news: ViewNews, materialName: string): string {
  const view = viewName(news.view, materialName);
  return news.dated
    ? fill(es.navigator.viewNewsDated, { view, name: news.dated })
    : fill(es.navigator.viewNews, { view });
}
