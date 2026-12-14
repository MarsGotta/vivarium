// Plain TypeScript, no framework: how a planned delivery date is checked and worded.
import { es, fill } from '../copy/es';

/** Whether `text` is a calendar day written as `YYYY-MM-DD`, and a day that exists. */
export function isIsoDate(text: string): boolean {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(text) || text.startsWith('0000-')) return false;
  const date = utcDate(text);
  return Number.isFinite(date.getTime()) && date.toISOString().slice(0, 10) === text;
}

function utcDate(date: string): Date {
  return new Date(`${date}T00:00:00Z`);
}

/** The weekday, day and month of the civil date, independent of the computer's time zone. */
function calendarOfDate(date: string): { weekday: number; day: number; month: number } | null {
  if (!isIsoDate(date)) return null;
  const moment = utcDate(date);
  return { weekday: moment.getUTCDay(), day: moment.getUTCDate(), month: moment.getUTCMonth() };
}

/** "vie 12 dic", as the header shows it. */
export function shortPlanned(date: string): string {
  const calendar = calendarOfDate(date);
  if (!calendar) return es.planned.none;
  return fill(es.planned.short, {
    weekday: es.when.shortWeekdays[calendar.weekday] ?? '',
    day: String(calendar.day),
    month: es.versions.shortMonths[calendar.month] ?? '',
  });
}

export function longDate(date: string): string {
  const calendar = calendarOfDate(date);
  if (!calendar) return es.planned.none;
  return fill(es.planned.date, {
    weekday: es.when.weekdays[calendar.weekday] ?? '',
    day: String(calendar.day),
    month: es.when.months[calendar.month] ?? '',
  });
}

/** The full planned delivery label on the library card. */
export function longPlanned(date: string): string {
  return fill(es.planned.long, { date: longDate(date) });
}

/** «Próxima entrega prevista: dom 13 dic», the library card's line, with the short date. */
export function shortPlannedLine(date: string): string {
  const calendar = calendarOfDate(date);
  if (!calendar) return es.planned.none;
  const short = fill(es.planned.shortDate, {
    weekday: es.when.shortWeekdays[calendar.weekday] ?? '',
    day: String(calendar.day),
    month: es.versions.shortMonths[calendar.month] ?? '',
  });
  return fill(es.planned.long, { date: short });
}

/** The name of the header's control: "Entrega prevista: viernes 12 de diciembre. Cambiar fecha". */
export function plannedName(date: string | null): string {
  return fill(es.planned.name, { date: date ? longDate(date) : es.planned.none.toLocaleLowerCase('es') });
}

/** "viernes 12 de diciembre", the day alone. */
export function plannedDay(date: string): string {
  return longDate(date);
}

/** "13 dic", a day written the short way in Spanish; a day that is not one is given back as it was written. */
export function shortDay(date: string): string {
  const calendar = calendarOfDate(date);
  if (!calendar) return date;
  return `${calendar.day} ${es.versions.shortMonths[calendar.month] ?? ''}`.trim();
}
