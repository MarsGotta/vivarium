// The three sentences that show how the names of the levels will read (P28, NuevaObra).
import { es, fill } from '../../copy/es';
import type { SpeciesLevel } from '../../engine/bindings';

export function readsAs(levels: readonly SpeciesLevel[]): string {
  const unit = levels.at(-1);
  const [top] = levels;
  const copy = es.levels;
  if (!unit?.singular.trim() || !top) return copy.unnamed;
  const lower = (word: string): string => word.trim().toLocaleLowerCase('es');
  const forms = unit.gender === 'feminine' ? copy.feminine : copy.masculine;
  const inside = levels.length > 1 && top.singular.trim()
    ? fill(top.gender === 'feminine' ? copy.feminine.inside : copy.masculine.inside, { top: lower(top.singular) })
    : '';
  return fill(forms.reads, { unit: lower(unit.singular), units: lower(unit.plural), inside });
}
