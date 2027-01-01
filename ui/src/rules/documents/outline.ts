// Plain TypeScript, no framework: how the Escaleta's view words a row and which sections start open.
import { agree, es, fill } from '../../copy/es';
import type { NodeStatus, OutlineRow, OutlineSection, TypeInfo } from '../../engine/bindings';
import { isIsoDate } from '../dates';

/** The word for a status, agreeing with the type's noun, or null when it says nothing. */
export function rowStatus(status: NodeStatus | null, level: TypeInfo | null): string | null {
  const gender = level?.gender ?? 'feminine';
  if (status === 'draft') return es.status.draft;
  if (status === 'approved') return agree(es.state.approved, gender);
  if (status === 'scheduled') return agree(es.state.scheduled, gender);
  if (status === 'published') return agree(es.status.published, gender);
  return null;
}

/** «publicada · vie 11 dic»: the status with its day, when the branch has one. A draft's day is not said here. */
export function statusWithDay(status: NodeStatus | null, level: TypeInfo | null, day: string | null): string | null {
  const word = rowStatus(status, level);
  if (!word) return null;
  const shown = day && status !== 'draft' ? shortDay(day) : null;
  return shown ? fill(es.outline.dayJoin, { status: word, day: shown }) : word;
}

/** «vie 20 nov»: a day as the row says it, apart from the words that say what the day is for. */
export function shortDay(day: string): string | null {
  if (!isIsoDate(day)) return null;
  const moment = new Date(`${day}T00:00:00Z`);
  return fill(es.outline.day, {
    weekday: es.when.shortWeekdays[moment.getUTCDay()] ?? '',
    day: String(moment.getUTCDate()),
    month: es.versions.shortMonths[moment.getUTCMonth()] ?? '',
  });
}

/** Published sections start folded, unless the author's thread is in them. */
export function startsOpen(section: OutlineSection): boolean {
  return section.resume || !section.published;
}

/** The columns a section's rows have: only what some row of the work says. */
export interface OutlineColumns {
  readonly pointOfView: boolean;
  readonly words: boolean;
  readonly types: boolean;
}

/** Which columns the rows need: only what some row says. */
export function columnsOf(sections: readonly OutlineSection[]): OutlineColumns {
  const rows: OutlineRow[] = sections.flatMap((section) => section.rows);
  return {
    pointOfView: rows.some((row) => row.pointOfView !== null),
    words: rows.some((row) => row.words !== null),
    types: rows.some((row) => row.typed),
  };
}

/** The words of a row as a number the author reads: «1 240». */
export function wordsText(words: number): string {
  return words.toLocaleString('es').replace(/ /g, ' ');
}

/** Whether the section is a branch, with a title that opens its own document, and not the texts at the top of the work. */
export function hasHeading(section: OutlineSection): boolean {
  return section.id !== null;
}

/** The grid of a row: the title takes what is left, and each column the work uses has its own width. */
export function columnsTemplate(columns: OutlineColumns): string {
  return ['minmax(0, 1fr)', columns.types ? 'var(--vv-outline-type)' : '', 'var(--vv-outline-status)', columns.pointOfView ? 'var(--vv-outline-pov)' : '', columns.words ? 'var(--vv-outline-words)' : '']
    .filter(Boolean)
    .join(' ');
}
