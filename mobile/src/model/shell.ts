// Which column the wide shell draws beside a route. Pure, so the shell's choice is read without a window.
import type { Mode } from '../shell/wide';

/** Routes that are whole pages on the iPad, as their boards draw them: no sidebar beside them. */
const WHOLE_PAGES: ReadonlySet<string> = new Set(['biblioteca', 'ajustes', 'voz', 'documento', 'tu']);
const ROOTS: ReadonlySet<string> = new Set(['raices', 'raiz', 'mapa', 'cronologia', 'canon', 'tipo']);
const NOTEBOOK: ReadonlySet<string> = new Set(['cuaderno', 'decisiones', 'entregas', 'metricas']);

/** The sidebar's mode beside a route of the shell, or null for a whole page. Writing a part is read in Ramas. */
export function sidebarMode(route: string): Mode | null {
  if (WHOLE_PAGES.has(route)) return null;
  if (ROOTS.has(route)) return 'raices';
  if (NOTEBOOK.has(route)) return 'cuaderno';
  return 'ramas';
}
