// Plain TypeScript, no framework: the sentences the check panel builds from the slips it was given.
// The count line names only the kinds that are present, in the order the canvas lists them.
import { es, fill } from '../copy/es';
import type { NormKind, NormSlip } from '../engine/bindings';

const ORDER: readonly NormKind[] = ['dash', 'quotes', 'opening', 'dots', 'space'];

function label(kind: NormKind, count: number): string {
  switch (kind) {
    case 'dash':
      return count === 1 ? es.norm.raya : es.norm.rayas;
    case 'quotes':
      return es.norm.comillas;
    case 'opening':
      return count === 1 ? es.norm.opening : es.norm.openings;
    case 'dots':
      return es.norm.dots;
    case 'space':
      return es.norm.space;
  }
}

/** "3 avisos de norma: 2 rayas, 1 comillas", or "Norma" when there are none (its row then says «en orden» at its right). */
export function normLine(slips: readonly NormSlip[]): string {
  if (slips.length === 0) return es.norm.clean;
  const parts = ORDER.map((kind) => ({ kind, count: slips.filter((slip) => slip.kind === kind).length }))
    .filter((part) => part.count > 0)
    .map((part) => `${part.count} ${label(part.kind, part.count)}`);
  const noun = slips.length === 1 ? es.norm.aviso : es.norm.avisos;
  return `${slips.length} ${noun} ${es.norm.deNorma}: ${parts.join(', ')}`;
}

/** The fix button: "Arreglar los 3". */
export function fixLabel(count: number): string {
  return fill(es.norm.fix, { n: String(count) });
}
