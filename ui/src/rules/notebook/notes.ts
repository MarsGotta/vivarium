// Plain TypeScript, no framework: the lines of the list of Notas, its filters and the order it keeps while a note is open.
import { notes as copy } from '../../copy/notes';
import { es, fill } from '../../copy/es';
import type { NotebookEntry } from '../../engine/bindings';
import { calendarOf } from '../time';

/** Which notes the list shows. */
export type NoteFilter = 'all' | 'mine' | 'talks';

/** A line of the list. */
export interface NoteRow {
  readonly key: string;
  readonly title: string;
  /** The day, before the words. */
  readonly day: string;
  readonly line: string;
  readonly talk: boolean;
}

/** «14 dic» for a day written `YYYY-MM-DD` (what follows the day is left out), or the word for today. */
export function noteDay(written: string | null, today: string, todayWord: string = copy.today): string {
  const day = written?.slice(0, 10) ?? '';
  if (day === today) return todayWord;
  const [, month, date] = /^\d{4}-(\d{2})-(\d{2})$/.exec(day) ?? [];
  return month && date ? `${Number(date)} ${es.versions.shortMonths[Number(month) - 1] ?? ''}` : written ?? '';
}

/** The second line of a note: what it says, or what is missing in it. */
export function noteLine(untitled: boolean, excerpt: string): string {
  if (untitled) return copy.untitled;
  return excerpt || copy.noText;
}

export function noteRow(key: string, entry: NotebookEntry, today: string, unsaved: boolean): NoteRow {
  return {
    key,
    title: entry.title,
    day: noteDay(entry.edited ?? entry.date, today),
    line: unsaved ? copy.unsaved : noteLine(entry.untitled, entry.excerpt),
    talk: entry.conversation !== undefined,
  };
}

/** The filters with their counts; none while there are notes of one kind only. */
export function noteFilters(rows: readonly NoteRow[]): readonly { filter: NoteFilter; label: string }[] {
  const talks = rows.filter((row) => row.talk).length;
  if (talks === 0 || talks === rows.length) return [];
  return [
    { filter: 'all', label: fill(copy.all, { count: String(rows.length) }) },
    { filter: 'mine', label: fill(copy.mine, { count: String(rows.length - talks) }) },
    { filter: 'talks', label: fill(copy.talks, { count: String(talks) }) },
  ];
}

export function filtered(rows: readonly NoteRow[], filter: NoteFilter): readonly NoteRow[] {
  return filter === 'all' ? rows : rows.filter((row) => row.talk === (filter === 'talks'));
}

/** The order of the keys while a note stays open: as they were, with the new ones on top and the gone ones out. */
export function keptOrder(now: readonly string[], before: readonly string[]): readonly string[] {
  const known = new Set(before);
  const there = new Set(now);
  return [...now.filter((key) => !known.has(key)), ...before.filter((key) => there.has(key))];
}

/** Today as the engine dates a note: `YYYY-MM-DD` on the clock of this computer. */
export function todayIso(seconds: number): string {
  const { year, month, day } = calendarOf(seconds);
  const two = (value: number): string => String(value).padStart(2, '0');
  return `${year}-${two(month + 1)}-${two(day)}`;
}

/** The words of a new note's line before it has a file: its title, or the first line of its text. */
export function draftRow(key: string, title: string, lines: readonly string[], unsaved: boolean): NoteRow {
  const first = lines.find((line) => line.trim())?.trim() ?? '';
  const named = title.trim();
  return { key, title: named || first, day: copy.today, line: unsaved ? copy.unsaved : noteLine(!named, first), talk: false };
}
