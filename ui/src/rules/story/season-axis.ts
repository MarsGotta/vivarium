// The axis of LibreCrono, on the Mac and on the phone: the scale the dates ask for and where each falls on it. The scales and
// the one that is asked for are those of the chronology of a story (`timeline_dates.rs` in the engine, which this follows):
// days when all of them are days of one month, months when some is finer than a year and none is of another, centuries when
// they span more than two, years otherwise. Dates that name no year are drawn over the months of any year. Plain TypeScript;
// today comes in as a value. The cases both must answer alike are in `crates/engine/src/story/index/maps/timeline_scales.json`, read
// by the tests of `timeline_dates.rs` and by `tests/whole/journeys/season-axis-rules.test.mjs`.
import { datesCopy } from '../../copy/dates';
import type { Dating, Day, Season, SeasonRow } from './seasons';

export type Scale = 'anyYear' | 'days' | 'months' | 'years' | 'centuries';

export interface Tick {
  readonly label: string;
  /** Today falls in it. */
  readonly now: boolean;
}

export interface Axis {
  readonly scale: Scale;
  readonly ticks: readonly Tick[];
  /** The first unit drawn and how many there are. */
  readonly start: number;
  readonly count: number;
  /** The places in the legend of the properties that draw something in this scale, in order: who takes which colour. */
  readonly drawn: readonly number[];
}

export interface Bar {
  readonly season: Season;
  /** Its property's place among those that draw: the colour it takes. */
  readonly ink: number;
  /** The line of its row it is drawn on, from 1: two that share a unit do not share a line. */
  readonly lane: number;
  /** Where it starts and how much of the axis it takes, from 0 to 1. */
  readonly left: number;
  readonly width: number;
}

type Span = readonly [number, number];

const DAY_MS = 86_400_000;
const ROMAN: readonly (readonly [number, string])[] = [[100, 'C'], [90, 'XC'], [50, 'L'], [40, 'XL'], [10, 'X'], [9, 'IX'], [5, 'V'], [4, 'IV'], [1, 'I']];
/** The steps a tick may take, by scale. */
const STEPS: Readonly<Record<Exclude<Scale, 'anyYear'>, readonly number[]>> = {
  days: [1, 2, 5, 7, 14],
  months: [1, 2, 3, 6, 12],
  years: [1, 2, 5, 10, 20, 25, 50, 100, 200, 500, 1000, 5000],
  centuries: [1, 2, 5, 10, 20, 50],
};

/** Years with no gap at the era: 1 a. C. is 0. */
const astronomical = (year: number): number => (year < 0 ? year + 1 : year);

function dayIndex(year: number, month: number, day: number): number {
  const at = new Date(Date.UTC(2000, month - 1, day));
  at.setUTCFullYear(astronomical(year));
  return Math.round(at.getTime() / DAY_MS);
}

/** The unit of a scale one end of a date falls in; an end said coarsely starts or ends where its words do. */
const UNIT: Readonly<Record<Exclude<Scale, 'anyYear'>, (day: Day, end: boolean) => number>> = {
  days: (at, end) => {
    const month = at.month ?? (end ? 12 : 1);
    return at.day === null && end ? dayIndex(at.year, month + 1, 1) - 1 : dayIndex(at.year, month, at.day ?? 1);
  },
  months: (at, end) => astronomical(at.year) * 12 + (at.month ?? (end ? 12 : 1)) - 1,
  years: (at) => astronomical(at.year),
  centuries: (at) => Math.floor((astronomical(at.year) - 1) / 100),
};

const spanOf = (scale: Exclude<Scale, 'anyYear'>, dating: Dating): Span => [UNIT[scale](dating.from, false), UNIT[scale](dating.to, true)];

/** The stretches of a season on a scale: none when it does not fit in it. */
function spans(scale: Scale, season: Season): readonly Span[] {
  if (scale !== 'anyYear') return season.dated ? [spanOf(scale, season.dated)] : [];
  const { from, to } = season;
  if (from === null || to === null) return [];
  // A span over the new year is drawn on both sides.
  return from <= to ? [[from - 1, to - 1]] : [[0, to - 1], [from - 1, 11]];
}

/** How finely a date is said: 0 a day, 1 a month, 2 a year or more. */
function grain(dating: Dating): number {
  const ends = [dating.from, dating.to].map((at) => (at.day !== null ? 0 : at.month !== null ? 1 : 2));
  return dating.epoch ? 2 : Math.max(...ends);
}

const extent = (scale: Exclude<Scale, 'anyYear'>, datings: readonly Dating[]): Span => {
  const all = datings.map((dating) => spanOf(scale, dating));
  return [Math.min(...all.map((span) => span[0])), Math.max(...all.map((span) => span[1]))];
};

const oneYear = (datings: readonly Dating[]): boolean =>
  datings.every((one) => one.from.year === datings[0]!.from.year && one.to.year === one.from.year);

const oneMonth = (datings: readonly Dating[]): boolean =>
  oneYear(datings) && datings.every((one) => grain(one) === 0 && one.from.month === datings[0]!.from.month && one.to.month === one.from.month);

/** The scale the dates with a year ask for. */
function asked(datings: readonly Dating[]): Scale {
  if (oneMonth(datings)) return 'days';
  if (oneYear(datings) && datings.some((one) => grain(one) < 2)) return 'months';
  // As the engine counts it: the years as written, so that the era adds none.
  const years = datings.flatMap((one) => [one.from.year, one.to.year]);
  return Math.max(...years) - Math.min(...years) > 200 ? 'centuries' : 'years';
}

/** Whether dates are fine and close enough to be seen on the days or the months of a calendar. */
function fits(scale: 'days' | 'months', datings: readonly Dating[]): boolean {
  const [finest, longest] = scale === 'days' ? [0, 62] : [1, 36];
  const [first, last] = extent(scale, datings);
  return datings.every((one) => grain(one) <= finest) && last - first < longest;
}

export interface Scales {
  /** The scales this work can show. */
  readonly possible: readonly Scale[];
  /** The one it opens in: the one most of its dates ask for. */
  readonly opens: Scale;
}

export function scalesOf(rows: readonly SeasonRow[]): Scales {
  const seasons = rows.flatMap((row) => row.seasons);
  const datings = seasons.flatMap((season) => season.dated ?? []);
  const yearless = seasons.filter((season) => season.from !== null).length;
  if (!datings.length) return { possible: ['anyYear'], opens: 'anyYear' };
  const dated = asked(datings);
  const calendar = (['days', 'months'] as const).filter((scale) => scale === dated || fits(scale, datings));
  const possible: Scale[] = [...(yearless ? ['anyYear' as const] : []), ...calendar, 'years', 'centuries'];
  return { possible, opens: yearless && yearless >= datings.length ? 'anyYear' : dated };
}

function roman(number: number): string {
  let left = number;
  let said = '';
  for (const [value, letters] of ROMAN) {
    for (; left >= value; left -= value) said += letters;
  }
  return said;
}

const short = (month: number): string => datesCopy.months[month]!.slice(0, 3);

const LABEL: Readonly<Record<Exclude<Scale, 'anyYear'>, (unit: number, era: string, first: boolean) => string>> = {
  days: (unit) => {
    const at = new Date(unit * DAY_MS);
    return `${at.getUTCDate()} ${short(at.getUTCMonth())}`;
  },
  months: (unit, _era, first) => {
    const month = ((unit % 12) + 12) % 12;
    return first || month === 0 ? `${short(month)} ${Math.floor(unit / 12)}` : short(month);
  },
  years: (unit, era) => (unit <= 0 ? `${1 - unit} ${era}` : String(unit)),
  centuries: (unit, era) => `${datesCopy.century} ${unit >= 0 ? roman(unit + 1) : `${roman(-unit)} ${era}`}`,
};

/** The columns of an axis with dates of years: at most `most` ticks, of a round step. */
function calendarAxis(scale: Exclude<Scale, 'anyYear'>, datings: readonly Dating[], today: Day, most: number): Omit<Axis, 'drawn'> {
  const [first, last] = extent(scale, datings);
  const steps = STEPS[scale];
  const startOf = (step: number): number => Math.floor(first / step) * step;
  const step = steps.find((one) => Math.ceil((last - startOf(one) + 1) / one) <= most) ?? steps.at(-1)!;
  // A date alone still has something at each side of it.
  const length = Math.max(Math.min(4, most), Math.ceil((last - startOf(step) + 1) / step));
  const start = startOf(step);
  const now = UNIT[scale](today, false);
  const era = datings[0]!.era;
  const ticks = Array.from({ length }, (_, at) => {
    const unit = start + at * step;
    return { label: LABEL[scale](unit, era, at === 0), now: now >= unit && now < unit + step };
  });
  return { scale, ticks, start, count: length * step };
}

/** By the order of the legend, leaving out what has no bar here: a property that draws nothing takes no colour. */
function drawnIn(scale: Scale, rows: readonly SeasonRow[]): readonly number[] {
  const found = rows.flatMap((row) => row.seasons).filter((season) => spans(scale, season).length);
  return [...new Set(found.map((season) => season.colour))].sort((a, b) => a - b);
}

function columnsOf(rows: readonly SeasonRow[], scale: Scale, today: Day, most: number): Omit<Axis, 'drawn'> {
  const datings = rows.flatMap((row) => row.seasons.flatMap((season) => season.dated ?? []));
  if (scale !== 'anyYear' && datings.length) return calendarAxis(scale, datings, today, most);
  const ticks = datesCopy.months.map((_, at) => ({ label: short(at), now: today.month === at + 1 }));
  return { scale: 'anyYear', ticks, start: 0, count: 12 };
}

export function axisOf(rows: readonly SeasonRow[], scale: Scale, today: Day, most: number): Axis {
  const columns = columnsOf(rows, scale, today, most);
  return { ...columns, drawn: drawnIn(columns.scale, rows) };
}

/** The bars of a row on an axis, each on a line it shares with none that overlaps it. */
export function barsOn(axis: Axis, seasons: readonly Season[]): readonly Bar[] {
  const lanes: Span[][] = [];
  return seasons.flatMap((season) => {
    const found = spans(axis.scale, season);
    if (!found.length) return [];
    const free = lanes.findIndex((taken) => found.every(([from, to]) => taken.every(([other, end]) => to < other || from > end)));
    const lane = free < 0 ? lanes.push([]) - 1 : free;
    lanes[lane]!.push(...found);
    const ink = axis.drawn.indexOf(season.colour);
    return found.map(([from, to]) => ({ season, ink, lane: lane + 1, left: (from - axis.start) / axis.count, width: (to - from + 1) / axis.count }));
  });
}
