// The Escaleta on the iPhone and the iPad (P19, boards iPhoneEscaleta…iPadEscaletaTablero): what the desktop's rules do not already say.
// Every word of a kind of writing comes from the kit's types; only the words around them live here or in the desktop's copy.
import type { BranchMove, OutlineStation, OutlineUnit, OutlineView } from '@engine/bindings';
import { agree, es, fill } from '@ui/copy/es';
import { agreeing, capitalized, dropSide, groupToAddIn } from '@ui/rules/documents/outline-views';

import { outlineCopy } from '../../../copy/outline-copy';

const copy = es.outlineViews;

/** «Toca un episodio para ver sus partes. 7 de 14, publicadas.» */
export function toOpen(view: OutlineView): string {
  return fill(agree(outlineCopy.toOpen, view.stationType.gender), {
    noun: view.stationType.noun,
    units: view.unitType.plural,
    n: String(view.published),
    m: String(view.units),
    done: agreeing(view.states[0] ?? '', view.unitType.gender, true),
  });
}

export function addUnitLabel(view: OutlineView): string {
  return fill(agree(outlineCopy.addUnit, view.unitType.gender), { noun: view.unitType.noun });
}

export function addStationLabel(view: OutlineView): string {
  return fill(copy.add, { noun: view.stationType.noun });
}

export function openUnitLabel(unit: OutlineUnit, view: OutlineView): string {
  const type = unit.eve && view.eveType ? view.eveType : view.unitType;
  return fill(agree(outlineCopy.openUnit, type.gender), { noun: type.noun });
}

/** «4 · El temporal»: a station in a list or over one of its units. */
export function stationName(station: OutlineStation, at: number): string {
  return fill(copy.joined, { a: String(station.number ?? at + 1), b: station.name || copy.untitled });
}

/** The heading over an open station: «Episodio 4 · El temporal». */
export function stationHeading(station: OutlineStation, view: OutlineView): string {
  return station.heading || capitalized(view.stationType.noun);
}

/** Where a new unit goes at the end of a station: its last group, or the station itself. */
export function endOf(station: OutlineStation): string {
  return groupToAddIn(station, null);
}

/** Whether a «+» stands before the unit at `at`, and where what it adds goes; the desktop's strip has the same ones. */
export function gapBefore(station: OutlineStation, at: number): { readonly parent: string; readonly before: string } | null {
  const unit = station.units[at];
  if (!unit || at === 0 || unit.state === 'published' || unit.eve) return null;
  return { parent: groupToAddIn(station, unit), before: unit.id };
}

/** The unit with this id and its station. */
export function findUnit(view: OutlineView, id: string): { unit: OutlineUnit; station: OutlineStation; at: number } | null {
  for (const [at, station] of view.stations.entries()) {
    const unit = station.units.find((one) => one.id === id);
    if (unit) return { unit, station, at };
  }
  return null;
}

/** The units of a station «Ocultar publicadas» leaves in the column. */
export function shownUnits(station: OutlineStation, hide: boolean): readonly OutlineUnit[] {
  return hide ? station.units.filter((unit) => unit.state !== 'published') : station.units;
}

/** «Ocultar publicadas». */
export function hideLabel(view: OutlineView): string {
  return fill(copy.hide, { done: agreeing(view.states[0] ?? '', view.unitType.gender, true) });
}

/** A card or a column as it is on the screen. */
export interface Place {
  readonly id: string;
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
}

const holds = (place: Place, x: number, y: number) => x >= place.x && x <= place.x + place.width && y >= place.y && y <= place.y + place.height;

/**
 * Where a card let go at (x, y) goes: before or after the card under it, by the half it lands on, or at the end of the column under
 * it. Null over nothing and over itself.
 */
export function dropAt(x: number, y: number, dragged: string, cards: readonly Place[], columns: readonly Place[]): BranchMove | null {
  const card = cards.find((one) => holds(one, x, y));
  if (card) return card.id === dragged ? null : { kind: dropSide(card.y, card.height, y), target: card.id };
  const column = columns.find((one) => holds(one, x, y));
  return column ? { kind: 'into', target: column.id } : null;
}
