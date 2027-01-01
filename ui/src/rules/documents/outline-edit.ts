// Plain TypeScript, no framework: what the Escaleta's views do when the author changes something where it is (P19,
// EscaletaEstados): what pointing at a thing says, the question a move asks when it breaks the order of the days, a
// thread's strength press by press, a pasted scheme and what changed since the author last looked.
import { agree, es, fill } from '../../copy/es';
import type {
  OutlineGroup,
  OutlineLine,
  OutlineMark,
  OutlineMoveCheck,
  OutlineStation,
  OutlineUnit,
  OutlineView,
  SchemeStation,
  TypeInfo,
} from '../../engine/bindings';
import { capitalized, stateWord, stopDay, unitFoot } from './outline-views';
import { isIsoDate } from '../dates';
import type { TipText } from '../tip';

const copy = es.outlineViews;

/** What a unit's line says, as plain words. */
export function lineText(unit: OutlineUnit): string {
  return unit.line.map((run) => run.text).join('');
}

/** «1 (I) · Iris»: a unit with who tells it, as the Tablero and a pointed part name it. An eve's title says it already. */
export function cardTitle(unit: OutlineUnit): string {
  return !unit.eve && unit.narrator ? fill(copy.cardTitle, { card: unit.title, narrator: unit.narrator }) : unit.title;
}

/** Who the open card of a unit offers at once: who tells the units that are not an eve, and whoever tells this one. */
export function tellers(view: OutlineView, unit: OutlineUnit): string[] {
  const units = view.stations.flatMap((station) => station.units.filter((one) => !one.eve));
  return [...new Set([...units, unit].flatMap((one) => one.narrator ?? []))];
}

function unitsSaid(n: number, type: TypeInfo): string {
  return fill(copy.count, { n: String(n), units: n === 1 ? type.noun : type.plural });
}

/** A station pointed at: its number and name, what it tells, and its state, units and day. */
export function stationTip(station: OutlineStation, at: number, view: OutlineView): TipText {
  const foot = [capitalized(stateWord(station.state, view.states)), unitsSaid(station.units.length, view.unitType), stopDay(station.from)];
  return {
    title: fill(copy.joined, { a: String(station.number ?? at + 1), b: station.name }),
    body: station.summary,
    foot: foot.filter(Boolean).join(' · '),
  };
}

/** A group pointed at (a chapter): who tells it, what happens first in it and how many units it holds. */
export function groupTip(group: OutlineGroup, at: number, station: OutlineStation, view: OutlineView): TipText {
  const units = station.units.filter((unit) => !unit.eve && unit.group === at);
  const name = group.number ? `${capitalized(view.groupType?.noun ?? '')} ${group.number}` : group.label;
  return {
    title: group.narrator ? fill(copy.joined, { a: name, b: group.narrator }) : name,
    body: units.map(lineText).find(Boolean) ?? copy.noSummary,
    foot: unitsSaid(units.length, view.unitType),
  };
}

export function unitTip(unit: OutlineUnit, view: OutlineView): TipText {
  return { title: cardTitle(unit), body: lineText(unit) || copy.noSummary, foot: unitFoot(unit, view) };
}

/** What a mark of a thread says: it shows, it weighs, or the key moment the outline keeps. */
export function markWord(mark: OutlineMark, view: OutlineView): string {
  const strength = mark.key !== null ? 3 : mark.strength;
  return view.markWords[strength - 1] ?? '';
}

export function markTip(line: OutlineLine, mark: OutlineMark, station: OutlineStation, view: OutlineView): TipText {
  const title = fill(copy.threadTitle, { thread: line.name, station: station.name });
  const type = view.stationType;
  if (mark.key !== null) {
    const body = mark.turning ? mark.key : fill(copy.keyText, { label: view.keptLabel, text: mark.key });
    return { title, body, foot: copy.keyFoot };
  }
  const body = mark.strength === 2 ? fill(agree(copy.weighs, type.gender), { noun: type.noun }) : copy.shows;
  return { title, body, foot: fill(agree(copy.opensStation, type.gender), { noun: type.noun }) };
}

/** A press on a station while a thread is placed: it shows, it weighs, it is a key moment, it is taken away. */
export function nextStrength(strength: number): number {
  return (strength + 1) % 4;
}

/** «11 de octubre»: a day of the story as the question of a move says it. */
export function longDay(date: string | null): string {
  if (!date || !isIsoDate(date)) return '';
  return new Intl.DateTimeFormat('es', { day: 'numeric', month: 'long', timeZone: 'UTC' }).format(new Date(`${date}T00:00:00Z`));
}

/** The question a move that broke the order of the days asks once, after it lands. */
export interface DayQuestion {
  readonly title: string;
  readonly text: string;
  /** The day the unit takes when it follows its new place, and the one it keeps when it jumps back. */
  readonly follow: string;
  readonly keep: string;
}

export function dayQuestion(check: OutlineMoveCheck): DayQuestion | null {
  const breaks = check.breaks;
  if (!breaks) return null;
  const places = { beforePlace: check.placeFrom, afterPlace: check.placeTo, beforePrevious: check.neighbourDay, afterNext: check.neighbourDay };
  const follow = places[breaks];
  if (!follow || !check.from) return null;
  const days =
    !check.to || check.to === check.from
      ? fill(copy.onTheDay, { day: longDay(check.from) })
      : fill(copy.fromTo, { from: longDay(check.from), to: longDay(check.to) });
  return {
    title: fill(copy.breaksTitle, { part: check.part, days }),
    text: fill(copy.breaks[breaks], { place: check.place ?? '', neighbour: check.neighbour ?? '', day: longDay(follow) }),
    follow,
    keep: check.from,
  };
}

const HEADING = /^(?:#+\s*)?(?:[\p{L}]+\s+\d+\s*[·.:—-]\s*|\d+\s*[·.)—-]\s*)?/u;
const ITEM = /^(?:\s+[-*•]?\s*|[-*•]\s*)/;

/**
 * A pasted scheme: a line at the margin names a station («Episodio 1 · La llegada», «1. La llegada») and each line under it
 * that is indented or opens with a dash is one of its units. A first line that is a unit opens a station with no name.
 */
export function parseScheme(text: string): SchemeStation[] {
  const stations: { name: string; units: string[] }[] = [];
  for (const line of text.split(/\r?\n/)) {
    if (!line.trim()) continue;
    const item = ITEM.exec(line);
    if (!item) {
      stations.push({ name: line.replace(HEADING, '').trim(), units: [] });
      continue;
    }
    if (!stations.length) stations.push({ name: '', units: [] });
    stations.at(-1)?.units.push(line.slice(item[0].length).trim());
  }
  return stations;
}

/** What each unit says and who tells it, to tell later what changed. */
export function unitsSeen(view: OutlineView): ReadonlyMap<string, string> {
  return new Map(view.stations.flatMap((station) => station.units.map((unit) => [unit.id, `${unit.narrator ?? ''}\n${lineText(unit)}`] as const)));
}

/** The units that were there and now say something else. */
export function changedUnits(before: ReadonlyMap<string, string>, now: ReadonlyMap<string, string>): string[] {
  return [...now].flatMap(([id, said]) => (before.has(id) && before.get(id) !== said ? [id] : []));
}
