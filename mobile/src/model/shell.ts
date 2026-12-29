// Where each route of the shell belongs: the tab the iPhone lights, the tab the iPad's sidebar turns to, and whether the sidebar
// stands beside it. Pure, so the shell's choices are read without a window.
import type { TabName } from '../shell/phone';
import type { Mode } from '../shell/wide';

/** Routes that are whole pages on the iPad, as their boards draw them: they belong to the author space, not to the open work. */
const WHOLE_PAGES: ReadonlySet<string> = new Set(['biblioteca', 'ajustes', 'voz', 'tu', 'copia']);

/** The pages drawn over the whole width on the iPad's boards, with the sidebar folded until she brings it back. */
const FOLDED: ReadonlySet<string> = new Set(['documento', 'entregas', 'metricas', 'notas']);

const ROOTS: ReadonlySet<string> = new Set(['raices', 'raiz', 'mapa', 'tipo', 'plantillas']);
/** The views of «Vistas»: pages of the Árbol, like its documents. */
const TREE_VIEWS: ReadonlySet<string> = new Set(['cronologia', 'quien-sabe', 'canon', 'entregas']);
const NOTEBOOK: ReadonlySet<string> = new Set(['cuaderno', 'decisiones', 'revisiones', 'notas', 'metricas']);
const YOU: ReadonlySet<string> = new Set(['tu', 'biblioteca', 'ajustes', 'voz', 'copia']);

/** The four tabs themselves, and the screens that keep them in sight: every other one is pushed over them, with a way back. */
const WITH_TABS: ReadonlySet<string> = new Set(['ramas', 'raices', 'cuaderno', 'tu', 'biblioteca']);

/**
 * The sidebar's tab a route turns to, or null when the route leaves it as it is: the whole pages, which have no sidebar, and the pages
 * of the Árbol and Métricas, which stand over the three tabs and belong to none.
 */
export function sidebarMode(route: string): Mode | null {
  // Métricas is opened from the bar, over whichever tab she is on (iPadLibreMetricas).
  if (WHOLE_PAGES.has(route) || TREE_VIEWS.has(route) || ['documento', 'buscar', 'metricas'].includes(route)) return null;
  if (ROOTS.has(route)) return 'raices';
  if (NOTEBOOK.has(route)) return 'cuaderno';
  return 'ramas';
}

/** The sidebar's tab once a route opened, when `before` was the one in sight. */
export function modeAfter(before: Mode, route: string): Mode {
  return sidebarMode(route) ?? before;
}

/** What she chose for the sidebar, kept apart for the pages that fold it and for the rest: folding it once does not fold it everywhere. */
export interface SideChoice {
  readonly folding?: boolean;
  readonly beside?: boolean;
}

/** Métricas folds it only for a tree that tells a story: a guide's board keeps it beside the grid (iPadMetricas, iPadLibreMetricas). */
const folds = (route: string, story: boolean): boolean => FOLDED.has(route) && (story || route !== 'metricas');

const kindOf = (route: string, story: boolean): keyof SideChoice => (folds(route, story) ? 'folding' : 'beside');

/** Whether the route has a sidebar at all, folded or not. */
export function hasSidebar(route: string): boolean {
  return !WHOLE_PAGES.has(route);
}

/** Whether the sidebar is in sight beside the route: what she chose for pages of its kind, or what its board draws. */
export function sidebarShown(route: string, choice: SideChoice, story = true): boolean {
  return hasSidebar(route) && (choice[kindOf(route, story)] ?? !folds(route, story));
}

/** Her choice after she showed or hid the sidebar on a route. */
export function chooseSidebar(choice: SideChoice, route: string, shown: boolean, story = true): SideChoice {
  return { ...choice, [kindOf(route, story)]: shown };
}

/** The tab the iPhone lights on a route. The Árbol heads Ramas, so its pages are Ramas'. */
export function phoneTab(route: string): TabName {
  if (ROOTS.has(route)) return 'raices';
  if (NOTEBOOK.has(route)) return 'cuaderno';
  if (YOU.has(route)) return 'tu';
  return 'ramas';
}

/** Whether the iPhone draws its tabs under a route: writing takes the whole screen, and a pushed page has its way back instead. */
export function showsTabs(route: string): boolean {
  return WITH_TABS.has(route);
}
