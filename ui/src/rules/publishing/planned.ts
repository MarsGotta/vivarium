// Plain TypeScript, no framework: how a planned delivery date is checked and worded.
import { es, fill } from '../../copy/es';
import { dayParts, longDate } from '../dates';

/** "vie 12 dic", as the header shows it. */
export function shortPlanned(date: string): string {
  const calendar = dayParts(date);
  if (!calendar) return es.planned.none;
  return fill(es.planned.short, {
    weekday: es.when.shortWeekdays[calendar.weekday] ?? '',
    day: String(calendar.day),
    month: es.versions.shortMonths[calendar.month] ?? '',
  });
}

/** «Próxima entrega prevista: dom 13 dic», the library card's line, with the short date. */
export function shortPlannedLine(date: string): string {
  const calendar = dayParts(date);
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

