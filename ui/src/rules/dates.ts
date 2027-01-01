// Plain TypeScript, no framework: the days of the author's work as the interface says them, in short Spanish and never as
// `2026-12-13`. «dom 13 dic» for the day with its weekday, «13 dic 2026» for the day with its year.
import { es, fill } from '../copy/es';
import { calendarOf, daysBefore } from './time';

const ISO_DAY = /\b(\d{4})-(\d{2})-(\d{2})\b/g;

/** Whether `text` is a calendar day written as `YYYY-MM-DD`, and a day that exists. */
export function isIsoDate(text: string): boolean {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(text) || text.startsWith('0000-')) return false;
  const date = new Date(`${text}T00:00:00Z`);
  return Number.isFinite(date.getTime()) && date.toISOString().slice(0, 10) === text;
}

/** The days since 1970-01-01 of a `YYYY-MM-DD` day. */
export function dayNumber(day: string): number {
  const [year = 0, month = 1, date = 1] = day.split('-').map(Number);
  const y = month <= 2 ? year - 1 : year;
  const era = Math.floor(y / 400);
  const inEra = y - era * 400;
  const inYear = Math.floor((153 * ((month + 9) % 12) + 2) / 5) + date - 1;
  return era * 146_097 + inEra * 365 + Math.floor(inEra / 4) - Math.floor(inEra / 100) + inYear - 719_468;
}

/** What the calendar says of a day written `YYYY-MM-DD`, whatever the time zone of the computer; null when it is not a day. */
export function dayParts(date: string): { weekday: number; day: number; month: number; year: number } | null {
  if (!isIsoDate(date)) return null;
  const moment = new Date(`${date}T00:00:00Z`);
  return { weekday: moment.getUTCDay(), day: moment.getUTCDate(), month: moment.getUTCMonth(), year: moment.getUTCFullYear() };
}

/** «dom 13 dic» for a day written `YYYY-MM-DD`; the text itself when it is not a day. */
export function shortWeekday(date: string): string {
  const day = dayParts(date);
  if (!day) return date;
  return fill(es.dates.short, { weekday: es.when.shortWeekdays[day.weekday] ?? '', day: String(day.day), month: es.versions.shortMonths[day.month] ?? '' });
}

/** «13 dic 2026» for a day written `YYYY-MM-DD`; the text itself when it is not a day. */
export function shortDayYear(date: string): string {
  const day = dayParts(date);
  if (!day) return date;
  return fill(es.dates.withYear, { day: String(day.day), month: es.versions.shortMonths[day.month] ?? '', year: String(day.year) });
}

/** The text with every day written `YYYY-MM-DD` said as «13 dic 2026», for a line of someone's notes shown on a screen. */
export function spanishDays(text: string): string {
  return text.replace(ISO_DAY, (day) => shortDayYear(day));
}

/** «hoy», «ayer» or «el jueves 10»: the day of a moment in seconds, as a sentence says it. */
export function nearDay(seconds: number, now: number): string {
  const before = daysBefore(seconds, now);
  if (before === 0) return es.when.today;
  if (before === 1) return es.when.yesterday;
  const { weekday, day } = calendarOf(seconds);
  return fill(es.when.weekday, { weekday: `${es.when.weekdays[weekday] ?? ''} ${day}` });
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

/** "13 dic", a day written the short way in Spanish; a day that is not one is given back as it was written. */
export function shortDay(date: string): string {
  const calendar = dayParts(date);
  if (!calendar) return date;
  return `${calendar.day} ${es.versions.shortMonths[calendar.month] ?? ''}`.trim();
}

/** «viernes 12 de diciembre» for a day written `YYYY-MM-DD`. */
export function longDate(date: string): string {
  const calendar = dayParts(date);
  if (!calendar) return es.planned.none;
  return fill(es.planned.date, {
    weekday: es.when.weekdays[calendar.weekday] ?? '',
    day: String(calendar.day),
    month: es.when.months[calendar.month] ?? '',
  });
}

const LONG_NO_YEAR = new Intl.DateTimeFormat('es', { weekday: 'long', day: 'numeric', month: 'long', timeZone: 'UTC' });
/** The same of a day counted since 1970-01-01, which has no comma after the weekday either. */
export const longDayNoYear = (days: number): string => LONG_NO_YEAR.format(new Date(days * 86_400_000)).replace(',', '');
