// What the outline of a work that comes out together says in words (LibreOrden): the Mac's copy, filled with the work's own names.
import type { OutlineStation, OutlineUnit, OutlineView } from '@engine/bindings';
import { agree, es, fill } from '@ui/copy/es';
import { capitalized, shapeOf, stateWord } from '@ui/rules/documents/outline-views';

import { readingOrder as words } from '../../../copy/copy';

/** «7 de 14 temas aprobados · en orden de lectura». */
export function approvedLine(view: OutlineView): string {
  const counted = fill(es.outlineViews.ofTotalApproved, { n: String(view.published), m: String(view.units), units: view.unitType.plural, approved: agree(es.outlineViews.approved, view.unitType.gender) });
  return `${counted} · ${words.inOrder}`;
}

/** «3 temas», or «1 de 3 temas» while a station is half done. */
export function stationCount(view: OutlineView, station: OutlineStation): string {
  const total = station.units.length;
  const done = station.units.filter((unit) => shapeOf(unit.state) === 'pub').length;
  const noun = total === 1 ? view.unitType.noun : view.unitType.plural;
  return done > 0 && done < total ? fill(words.partly, { n: String(done), m: String(total), units: noun }) : `${total} ${noun}`;
}

/** What the reader takes from a station. A summary that goes on from «Quien lee sabrá» is said so; a sentence of its own stays as it is. */
export function knowsLine(station: OutlineStation, at: number): string | null {
  const summary = station.summary.trim();
  if (!summary) return null;
  const goesOn = summary.charAt(0) === summary.charAt(0).toLocaleLowerCase('es');
  if (!goesOn) return summary;
  return at === 0 ? `${es.outlineViews.knows} ${summary}` : `…${summary}`;
}

/** «aprobado», «borrador», «por escribir»: the view's word for a text's state. */
export function textState(view: OutlineView, unit: OutlineUnit): string {
  return stateWord(unit.state, view.states).toLocaleLowerCase('es');
}

/** «Bloque o tema», the iPad's button that adds either. */
export function addEither(view: OutlineView): string {
  return fill(words.either, { a: capitalized(view.stationType.noun), b: view.unitType.noun });
}
