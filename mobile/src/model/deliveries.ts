// What Entregas (P16) draws from the parts the engine gives. What it says is the desktop's (`ui/src/rules/deliveries.ts`,
// `calendar.ts` and `ui/src/copy`), shared as they are.
import { es, fill } from '@ui/copy/es';
import type { Delivery, TypeInfo } from '@engine/bindings';
import { dayOfPart, dayTitle, partsOn, type Kind } from '@ui/rules/deliveries';
import { monthGrid, shiftMonth } from '@ui/rules/calendar';
import { publishedType } from '@ui/rules/phrases';

export function kindOf(types: readonly TypeInfo[]): Kind {
  const type = publishedType(types);
  return { noun: type?.noun ?? es.metrics.noun, plural: type?.plural ?? es.board.parts, gender: type?.gender ?? 'feminine' };
}

/** «Diciembre», with its year when it is not this one or where there is room for it, as `iPadEntregas` writes it. */
export function monthTitle(key: string, today: string, dated = false): string {
  const [year, month] = key.split('-').map(Number) as [number, number];
  const name = es.when.months[month - 1] ?? '';
  const title = name.charAt(0).toLocaleUpperCase('es') + name.slice(1);
  return !dated && String(year) === today.slice(0, 4) ? title : `${title} ${year}`;
}

export interface Cell {
  readonly date: string;
  readonly day: number;
  readonly outside: boolean;
  readonly parts: readonly Delivery[];
}

/** The weeks of a month from Monday, each day with the parts that stand on it. */
export function monthWeeks(key: string, parts: readonly Delivery[]): Cell[][] {
  return monthGrid(key, []).weeks.map((week) =>
    week.map((cell) => ({ date: cell.date, day: cell.day, outside: cell.outside, parts: cell.outside ? [] : partsOn(parts, cell.date) })),
  );
}

export { shiftMonth };

/** How a day of the grid is read aloud: «Martes 15 de diciembre, 1 entrega». */
export function dayLabel(cell: Pick<Cell, 'date' | 'parts'>): string {
  const day = dayTitle(cell.date);
  const count = cell.parts.length;
  if (count === 0) return fill(es.calendar.dayFree, { day });
  return count === 1 ? fill(es.calendar.dayOne, { day }) : fill(es.calendar.dayMany, { day, count: String(count) });
}

/** A day as the board writes it inside a line: «martes 15 de diciembre». */
export function lowerDay(date: string): string {
  return dayTitle(date).toLocaleLowerCase('es');
}

/** The heading of the chosen day, under its month: «Martes 15». */
export function dayHeading(date: string): string {
  return dayTitle(date).replace(/ de \p{L}+$/u, '');
}

/** Whether the part had its day and that day went by. A day that passes changes nothing. */
export function wentBy(part: Delivery, today: string): boolean {
  const day = dayOfPart(part);
  return part.status !== 'published' && day !== null && day < today;
}
