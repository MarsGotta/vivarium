import { datesCopy as copy } from '../../copy/dates';
import { fill } from '../../copy/es';
import type { DatePart, Understanding } from '../../engine/bindings';

/** One end of a moment, in as much detail as was said. */
function endText(part: DatePart, era: string): string {
  const year = part.year === null ? '' : `${part.year}${part.beforeEra ? ` ${era}` : ''}`;
  const month = part.month === null ? '' : copy.months[part.month - 1];
  if (!month) return year;
  if (part.day !== null) return fill(year ? copy.dayMonthYear : copy.dayMonth, { day: String(part.day), month, year });
  return year ? fill(copy.monthYear, { month, year }) : month;
}

/** The line under a moment being written: what was understood, that it stays as text, or nothing. */
export function understoodLine(said: Understanding | null | undefined): string | null {
  if (!said || said.kind === 'story') return null;
  if (said.kind === 'text') return copy.asText;
  const from = endText(said.from, said.era);
  const to = endText(said.to, said.era);
  const span = from === to ? from : fill(copy.span, { from, to });
  const date = said.epoch ? fill(copy.epoch, { span }) : span;
  return fill(copy.understood, { date: said.approximate ? fill(copy.about, { date }) : date });
}
