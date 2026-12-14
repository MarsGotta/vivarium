// Plain TypeScript, no framework: the days of the author's work as the interface says them, in short Spanish and never as
// `2026-12-13`. «dom 13 dic» for the day with its weekday, «13 dic 2026» for the day with its year.
import { es, fill } from '../copy/es';
import { isIsoDate } from './planned';
import { calendarOf } from './time';

const ISO_DAY = /\b(\d{4})-(\d{2})-(\d{2})\b/g;

function parts(date: string): { weekday: number; day: number; month: number; year: number } | null {
  if (!isIsoDate(date)) return null;
  const moment = new Date(`${date}T00:00:00Z`);
  return { weekday: moment.getUTCDay(), day: moment.getUTCDate(), month: moment.getUTCMonth(), year: moment.getUTCFullYear() };
}

/** «dom 13 dic» for a day written `YYYY-MM-DD`; the text itself when it is not a day. */
export function shortDay(date: string): string {
  const day = parts(date);
  if (!day) return date;
  return fill(es.dates.short, { weekday: es.when.shortWeekdays[day.weekday] ?? '', day: String(day.day), month: es.versions.shortMonths[day.month] ?? '' });
}

/** «13 dic 2026» for a day written `YYYY-MM-DD`; the text itself when it is not a day. */
export function shortDayYear(date: string): string {
  const day = parts(date);
  if (!day) return date;
  return fill(es.dates.withYear, { day: String(day.day), month: es.versions.shortMonths[day.month] ?? '', year: String(day.year) });
}

/** The text with every day written `YYYY-MM-DD` said as «13 dic 2026», for a line of someone's notes shown on a screen. */
export function spanishDays(text: string): string {
  return text.replace(ISO_DAY, (day) => shortDayYear(day));
}

/** «14 de noviembre», or «14 de noviembre de 2025» when it is not this year: when a file last changed, in seconds. */
export function writtenDay(seconds: number, now: number): string {
  const day = calendarOf(seconds);
  const month = es.when.months[day.month] ?? '';
  const pattern = day.year === calendarOf(now).year ? es.when.date : es.when.dateOfYear;
  return fill(pattern, { day: String(day.day), month, year: String(day.year) }).replace(/^el /, '');
}

/** The text with every day written out in long Spanish («14 de noviembre de 2026») said short: «14 nov», with its year
 * when it is not `year`. For a line of someone's notes shown on a screen, such as a guide's first line. */
export function shortSpanishDays(text: string, year: number): string {
  const names: readonly string[] = es.when.months;
  const months = names.join('|');
  const long = new RegExp(`\\b(\\d{1,2}) de (${months})(?: de (\\d{4}))?\\b`, 'gi');
  return text.replace(long, (_whole, day: string, name: string, written?: string) => {
    const month = es.versions.shortMonths[names.indexOf(name.toLowerCase())] ?? name;
    return written && Number(written) !== year ? fill(es.dates.withYear, { day, month, year: written }) : `${day} ${month}`;
  });
}
