// Plain TypeScript, no framework: how the calendar lays out what the parts' own front matter says.
import { es } from '../copy/es';
import type { CalendarEntry } from '../engine/bindings';
import { isIsoDate } from './planned';

/** One day of a month, with the parts delivered, planned for or published on it. */
export interface DayCell {
  readonly day: number;
  readonly date: string;
  readonly entries: readonly CalendarEntry[];
}

/** A month drawn as weeks that start on Monday; a null cell is a day of another month. */
export interface MonthGrid {
  readonly key: string;
  readonly label: string;
  readonly weeks: readonly (readonly (DayCell | null)[])[];
}

export interface CalendarLayout {
  readonly months: readonly MonthGrid[];
  /** The approved parts that have no day yet. */
  readonly undated: readonly CalendarEntry[];
}

/** The weekday names the grid heads its columns with, Monday first. */
export function weekdayHeads(): string[] {
  const names = es.when.shortWeekdays;
  return [...names.slice(1), names[0] ?? ''];
}

/** Lays the entries out by month, from the first month with a part to the last, whatever day it is today. */
export function calendarLayout(entries: readonly CalendarEntry[]): CalendarLayout {
  const dated = entries.filter((entry) => entry.date !== null && isIsoDate(entry.date));
  const undated = entries.filter((entry) => entry.date === null || !isIsoDate(entry.date));
  const keys = [...new Set(dated.map((entry) => (entry.date ?? '').slice(0, 7)))].sort();
  return { months: keys.map((key) => month(key, dated)), undated };
}

function month(key: string, dated: readonly CalendarEntry[]): MonthGrid {
  const [year, number] = key.split('-').map(Number) as [number, number];
  const first = new Date(Date.UTC(year, number - 1, 1));
  const days = new Date(Date.UTC(year, number, 0)).getUTCDate();
  const lead = (first.getUTCDay() + 6) % 7;
  const cells: (DayCell | null)[] = Array.from({ length: lead }, () => null);
  for (let day = 1; day <= days; day += 1) {
    const date = `${key}-${String(day).padStart(2, '0')}`;
    cells.push({ day, date, entries: dated.filter((entry) => entry.date === date) });
  }
  while (cells.length % 7 !== 0) cells.push(null);
  const weeks: (DayCell | null)[][] = [];
  for (let at = 0; at < cells.length; at += 7) weeks.push(cells.slice(at, at + 7));
  return { key, label: `${es.when.months[number - 1] ?? ''} ${year}`, weeks };
}
