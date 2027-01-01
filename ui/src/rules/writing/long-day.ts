// Plain TypeScript, no framework: a day as it is written in a text, «3 de octubre de 1998».
import { es } from '../../copy/es';
import { isIsoDate } from '../dates';

/** The words of a day written `YYYY-MM-DD`; null when it is not a day. */
export function longDay(date: string): string | null {
  if (!isIsoDate(date)) return null;
  const [year, month, day] = date.split('-').map(Number);
  return `${day!} de ${es.when.months[month! - 1]!} de ${year!}`;
}
