// Plain TypeScript, no framework: how the Escaleta's two views (P19, DocEscaleta and DocEscaletaTablero) say what the engine
// read: the story's days, the state of a station or a unit by its shape, the lines and where they run, and the foot of a card.
import { agree, es, fill } from '../copy/es';
import type {
  DocumentKind,
  Gender,
  OutlineLine,
  OutlineMark,
  OutlineState,
  OutlineStation,
  OutlineUnit,
  OutlineView,
  TypeInfo,
  WorkDocument,
} from '../engine/bindings';
import { isIsoDate } from './planned';

const copy = es.outlineViews;

/** The shape a state is drawn with (`.vv-st`, `.de-dot`, `.de-sq`): full, half or empty. */
export type Shape = 'pub' | 'bor' | 'no';

export function shapeOf(state: OutlineState): Shape {
  return state === 'published' ? 'pub' : state === 'draft' ? 'bor' : 'no';
}

/** The state's word, from the kit's three: published, under way, to write. */
export function stateWord(state: OutlineState, words: readonly string[]): string {
  return words[state === 'published' ? 0 : state === 'draft' ? 1 : 2] ?? '';
}

/** What the work calls one of its documents: its kit's or the author's name for the outline, the interface's words for the rest. */
export function documentName(documents: readonly WorkDocument[] | undefined, kind: DocumentKind): string {
  return documents?.find((document) => document.kind === kind)?.name ?? es.documents[kind];
}

function day(date: string | null | undefined): { day: number; month: string; year: number } | null {
  if (!date || !isIsoDate(date)) return null;
  const [year, month, dayOfMonth] = date.split('-').map(Number);
  return { day: dayOfMonth ?? 0, month: es.versions.shortMonths[(month ?? 1) - 1] ?? '', year: year ?? 0 };
}

/** «20 nov»: a station's day under its stop. */
export function stopDay(date: string | null): string {
  const said = day(date);
  return said ? `${said.day} ${said.month}` : '';
}

/** «28 nov – 7 dic de 1998», «28 nov de 1998»: the days of the open station, with the year once. */
export function spanOf(from: string | null, to: string | null): string {
  const first = day(from);
  if (!first) return '';
  const last = day(to);
  if (!last) return `${first.day} ${first.month} de ${first.year}`;
  if (last.year !== first.year) return `${first.day} ${first.month} ${first.year} – ${last.day} ${last.month} ${last.year}`;
  return `${first.day} ${first.month} – ${last.day} ${last.month} de ${last.year}`;
}

export function capitalized(word: string): string {
  return word ? `${word[0]?.toLocaleUpperCase('es') ?? ''}${word.slice(1)}` : word;
}

/** A participle that agrees with what it says: «publicado» of parts is «publicadas». A word that is no participle stays. */
export function agreeing(word: string, gender: Gender, plural: boolean): string {
  const [first, ...rest] = word.split(' ');
  if (!first || !/[ao]$/.test(first)) return word;
  const agreed = `${first.slice(0, -1)}${gender === 'feminine' ? 'a' : 'o'}${plural ? 's' : ''}`;
  return [agreed, ...rest].join(' ');
}

/** «dos», «una»: a small count in words, as the heading of the open station says it. */
export function numberWord(n: number, gender: Gender): string {
  if (n === 1) return agree(copy.one, gender);
  return copy.numbers[n] ?? String(n);
}

/** «víspera y dos capítulos»: what the open station holds. */
export function composition(station: OutlineStation, view: OutlineView): string {
  const groupType = view.groupType;
  const grouped = groupType !== null && station.groups.length > 0;
  const count = grouped ? station.groups.length : station.units.length;
  if (!count) return '';
  const kind: TypeInfo = grouped ? groupType : view.unitType;
  const groups = `${numberWord(count, kind.gender)} ${count === 1 ? kind.noun : kind.plural}`;
  if (station.hasEve && view.eveType) return fill(copy.composition, { eve: view.eveType.noun, groups });
  return groups;
}

/** The last station the moss line of the stops runs to: the one being written, or the last when everything is published. */
export function reached(view: OutlineView): number {
  if (view.here !== null) return view.here;
  return view.stations.every((station) => station.state === 'published') ? view.stations.length - 1 : -1;
}

/** One stop of a line: its mark, and whether the line runs to its neighbour on each side. */
export interface LaneCell {
  readonly mark: OutlineMark | null;
  readonly left: boolean;
  readonly right: boolean;
}

/** Where one line appears along the stations: a mark where it does, and its run between two stations that both have one. */
export function lane(stations: readonly OutlineStation[], line: number): LaneCell[] {
  const marks = stations.map((station) => station.marks.find((mark) => mark.line === line) ?? null);
  return marks.map((mark, at) => ({
    mark,
    left: mark !== null && at > 0 && marks[at - 1] !== null,
    right: mark !== null && marks[at + 1] !== undefined && marks[at + 1] !== null,
  }));
}

/** The lines drawn: the author's choice when she made one, else the kit's first four that appear. By their place. */
export function visibleLines(lines: readonly OutlineLine[], chosen: readonly string[] | null): number[] {
  return lines.flatMap((line, at) => ((chosen ? chosen.includes(line.root) : line.shown) ? [at] : []));
}

/** The foot of a text's card in the Índice of another species: «Aprobado · 4 min», «Por escribir». */
export function readingFoot(unit: OutlineUnit, view: OutlineView): string {
  const word = capitalized(agreeing(stateWord(unit.state, view.states), view.unitType.gender, false));
  return unit.readingMinutes === null ? word : fill(copy.joined, { a: word, b: fill(copy.minutes, { n: String(unit.readingMinutes) }) });
}

/** The foot of a unit's card in the strip: «Publicada el 11 dic», «Borrador · abierta», «Por escribir». */
export function unitFoot(unit: OutlineUnit, view: OutlineView): string {
  const gender = unit.eve && view.eveType ? view.eveType.gender : view.unitType.gender;
  const word = capitalized(agreeing(stateWord(unit.state, view.states), gender, false));
  if (unit.state === 'published' && unit.publishedOn) return fill(copy.onDay, { state: word, day: stopDay(unit.publishedOn) });
  if (unit.current) return fill(copy.joined, { a: word, b: agree(copy.open, gender) });
  return word;
}

/** «3 partes»: how many units a station's column holds. */
export function columnMeta(station: OutlineStation, view: OutlineView): string {
  const n = station.units.length;
  return fill(copy.count, { n: String(n), units: n === 1 ? view.unitType.noun : view.unitType.plural });
}

/** «17 de 41 publicadas»: how many units are published, as the row of parts says it. */
export function unitsDone(view: OutlineView): string {
  const done = agreeing(view.states[0] ?? '', view.unitType.gender, true);
  return fill(copy.unitsDone, { n: String(view.published), m: String(view.units), done });
}

/** ⌥↑ or ⌥↓ alone, which move the focused part as in the navigator; null for any other key. */
export function moveKey(event: Pick<KeyboardEvent, 'key' | 'altKey' | 'ctrlKey' | 'metaKey' | 'shiftKey'>): 'up' | 'down' | null {
  if (!event.altKey || event.ctrlKey || event.metaKey || event.shiftKey) return null;
  return event.key === 'ArrowUp' ? 'up' : event.key === 'ArrowDown' ? 'down' : null;
}

/** The side of a card a dragged part lands on: before it over its upper half, after it over its lower half. */
export function dropSide(top: number, height: number, y: number): 'before' | 'after' {
  return y - top < height / 2 ? 'before' : 'after';
}
