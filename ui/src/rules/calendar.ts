// Plain TypeScript, no framework: how the calendar lays out what the parts' own front matter says.
import { es } from '../copy/es';
import type { CalendarEntry } from '../engine/bindings';
import { isIsoDate } from './planned';

/** One day of a month, with the parts delivered, planned for or published on it. */
export interface DayCell {
  readonly day: number;
  readonly date: string;
  readonly entries: readonly CalendarEntry[];
  /** A day of the month before or after, drawn only by its number to fill the first and the last week. */
  readonly outside: boolean;
}

/** A month drawn as weeks that start on Monday, the first and last filled with the days of the months beside it. */
export interface MonthGrid {
  readonly key: string;
  readonly label: string;
  readonly weeks: readonly (readonly DayCell[])[];
}

/** The entries that have a day and those that have none yet. */
export interface SplitEntries {
  readonly dated: readonly CalendarEntry[];
  /** The approved parts that have no day yet. */
  readonly undated: readonly CalendarEntry[];
}

/** The weekday names the grid heads its columns with, Monday first and with a capital, as Entregas draws them: «Lun». */
export function weekdayHeads(): string[] {
  const names = es.when.shortWeekdays;
  return [...names.slice(1), names[0] ?? ''].map((name) => `${name.charAt(0).toLocaleUpperCase('es')}${name.slice(1)}`);
}

export function splitEntries(entries: readonly CalendarEntry[]): SplitEntries {
  return {
    dated: entries.filter((entry) => entry.date !== null && isIsoDate(entry.date)),
    undated: entries.filter((entry) => entry.date === null || !isIsoDate(entry.date)),
  };
}

/** `YYYY-MM` of a day written `YYYY-MM-DD`. */
export function monthOf(date: string): string {
  return date.slice(0, 7);
}

/** The day of a moment in the author's own clock, as `YYYY-MM-DD`. */
export function dayOf(moment: Date): string {
  const pad = (value: number): string => String(value).padStart(2, '0');
  return `${moment.getFullYear()}-${pad(moment.getMonth() + 1)}-${pad(moment.getDate())}`;
}

/**
 * The month the calendar opens at: the month of `today` when parts stand in it, otherwise the month of the
 * part nearest to it, and `today`'s own when no part has a day.
 */
export function openingMonth(dated: readonly CalendarEntry[], today: string): string {
  const months = [...new Set(dated.map((entry) => monthOf(entry.date ?? '')))];
  if (months.length === 0 || months.includes(monthOf(today))) return monthOf(today);
  const distance = (key: string): number => Math.abs(monthIndex(key) - monthIndex(monthOf(today)));
  return months.reduce((best, key) => (distance(key) < distance(best) ? key : best));
}

function monthIndex(key: string): number {
  const [year, number] = key.split('-').map(Number) as [number, number];
  return year * 12 + number - 1;
}

/** The month `delta` months from `key`. */
export function shiftMonth(key: string, delta: number): string {
  const index = monthIndex(key) + delta;
  const year = Math.floor(index / 12);
  return `${String(year).padStart(4, '0')}-${String((index % 12) + 1).padStart(2, '0')}`;
}

/** One month as weeks that start on Monday, with the parts that have a day in it and the days of the months beside it. */
export function monthGrid(key: string, dated: readonly CalendarEntry[]): MonthGrid {
  const [year, number] = key.split('-').map(Number) as [number, number];
  const lead = (new Date(Date.UTC(year, number - 1, 1)).getUTCDay() + 6) % 7;
  const days = new Date(Date.UTC(year, number, 0)).getUTCDate();
  const count = Math.ceil((lead + days) / 7) * 7;
  const cells = Array.from({ length: count }, (_, at) => dayCell(new Date(Date.UTC(year, number - 1, at - lead + 1)), key, dated));
  const weeks: DayCell[][] = [];
  for (let at = 0; at < cells.length; at += 7) weeks.push(cells.slice(at, at + 7));
  return { key, label: `${es.when.months[number - 1] ?? ''} ${year}`, weeks };
}

function dayCell(moment: Date, key: string, dated: readonly CalendarEntry[]): DayCell {
  const pad = (value: number): string => String(value).padStart(2, '0');
  const date = `${moment.getUTCFullYear()}-${pad(moment.getUTCMonth() + 1)}-${pad(moment.getUTCDate())}`;
  const outside = monthOf(date) !== key;
  return { day: moment.getUTCDate(), date, outside, entries: outside ? [] : dated.filter((entry) => entry.date === date) };
}
