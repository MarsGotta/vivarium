// What the parts of the Recorrido share: the columns of its grid and the station whose units stand below it.
import type { OutlineStation, OutlineView } from '../../../engine/bindings';

/** The grid of the Recorrido: the labels' column, then one column per station (DocEscaleta: `150px repeat(9, 1fr)`). */
export function gridColumns(outline: OutlineView): string {
  return `150px repeat(${Math.max(outline.stations.length, 1)}, minmax(0, 1fr))`;
}

/** The station whose units stand below the Recorrido: the one the author opened, or the one she is writing. */
export function selectedStation(outline: OutlineView, chosen: string | null): OutlineStation | null {
  const stations = outline.stations;
  const here = outline.here;
  return stations.find((station) => station.id === chosen) ?? (here === null ? stations[0] : stations[here]) ?? null;
}
