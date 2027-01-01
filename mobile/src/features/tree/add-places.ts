// Where the «+» of Ramas can put a new branch, around the one she is writing: one more beside it, inside the branch that holds it,
// and one more at the top of the work. Each is named by the Mac's rule («Nuevo tema en el bloque 3», «Nuevo bloque»).
import type { AddOption } from '@engine/bindings';

import type { WorkView } from '../../platform/payload';

export function addPlaces(view: Pick<WorkView, 'nodes'>, around: string | null): AddOption[] {
  const current = view.nodes.find((node) => node.id === around) ?? view.nodes.filter((node) => !node.container).at(-1);
  if (!current) return [];
  const parent = view.nodes.find((node) => node.id === current.parentId);
  const top = view.nodes.find((node) => node.depth === 0 && node.container);
  const beside: AddOption[] = parent
    ? [{ parent: { id: parent.id, label: parent.label, number: parent.numberText ?? '', level: parent.level, folder: parent.folder === true }, level: current.level, suggested: true }]
    : [];
  return [...beside, ...(top ? [{ parent: null, level: top.level, suggested: false }] : [])];
}
