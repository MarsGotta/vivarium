import { es } from '../../../copy/es';
import { kindOf } from '../../../rules/roots/properties';

/** The name and the icon of what a property holds; one Vivarium does not know is shown as text. */
export function kindMark(holds: string): { label: string; icon: string } {
  return es.rootPage.kinds[kindOf(holds) ?? 'text'];
}
