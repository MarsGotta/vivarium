// Why a view of the Árbol is there, with how much it has to show (AjustesArbol, P28).
import { es, fill } from '../../copy/es';
import type { ViewKind } from '../../engine/bindings';

export interface ViewCounts {
  readonly datedRoots: number;
  readonly knowingRoots: number;
  readonly materialCount: string | null;
}

export function viewReason(kind: ViewKind, counts: ViewCounts): string {
  const copy = es.treeSettings;
  const counted = (words: { readonly one: string; readonly many: string }, n: number): string => (n === 1 ? words.one : fill(words.many, { n: String(n) }));
  if (kind === 'chronology' && counts.datedRoots) return counted(copy.datedRoots, counts.datedRoots);
  if (kind === 'discoveries' && counts.knowingRoots) return counted(copy.knowingRoots, counts.knowingRoots);
  const material = counts.materialCount ?? '';
  const count = /^\d+$/.test(material) ? counted(copy.things, Number(material)) : material;
  return fill(copy.reasons[kind], { count });
}
