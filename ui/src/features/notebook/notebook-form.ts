import type { EntryMedia, NotebookEdit, NotebookEntry } from '../../engine/bindings';
import { titleOf } from '../../rules/notebook/entries';

/** What the form of an entry holds, field by field. */
export interface EntryValues {
  readonly title: string;
  readonly date: string;
  readonly now: string;
  readonly replaces: string;
  readonly decidedBy: string;
  readonly state: string;
  readonly text: string;
  /** The entry's pictures, sounds and films: not part of the text box, which holds the prose only. */
  readonly media: readonly EntryMedia[];
  readonly about: string;
  readonly phrases: readonly string[];
}

/** The form with what she has changed in it, and the entry her changes are over. */
export interface EntryForm {
  readonly over: NotebookEntry;
  readonly values: EntryValues;
}

/** The form as an entry fills it. The heading is the title the list shows, whole; it only becomes the file's when she changes it. */
export function valuesOf(entry: NotebookEntry): EntryValues {
  return {
    title: titleOf(entry),
    date: entry.date ?? '',
    now: entry.decision ?? '',
    replaces: entry.replaces ?? '',
    decidedBy: entry.decidedBy ?? '',
    state: entry.state ?? '',
    text: entry.text,
    media: entry.media,
    about: entry.about ?? '',
    phrases: entry.phrases,
  };
}

const same = (a: unknown, b: unknown): boolean => (typeof a === 'string' && typeof b === 'string' ? a.trim() === b.trim() : JSON.stringify(a) === JSON.stringify(b));

/** Her changes over the entry, and only those. */
export function editOf({ over, values }: EntryForm): NotebookEdit {
  const before = valuesOf(over);
  const changed = <Key extends keyof EntryValues>(key: Key): EntryValues[Key] | null => (same(values[key], before[key]) ? null : values[key]);
  const media = changed('media');
  const phrases = changed('phrases');
  return {
    title: changed('title'),
    date: changed('date'),
    about: changed('about'),
    decidedBy: changed('decidedBy'),
    decision: changed('now'),
    replaces: changed('replaces'),
    state: changed('state'),
    phrases: phrases && [...phrases],
    text: changed('text'),
    media: media && [...media],
  };
}

/** Whether the form has a change of hers to save. */
export const saysMore = (form: EntryForm): boolean => Object.values(editOf(form)).some((value) => value !== null);

/**
 * The form once its entry was read again: what she did not touch is what the entry says now, and what she typed stays. Her changes
 * are over the new entry unless it changed one of the same fields: then they stay over the one she saw, and saving them says so.
 * `before` is what the form held when her changes began: the entry's own words, or what was sent when the entry is her save.
 */
export function followEntry({ over, values }: EntryForm, entry: NotebookEntry, before = valuesOf(over)): EntryForm {
  const after = valuesOf(entry);
  const keys = Object.keys(after) as (keyof EntryValues)[];
  const hers = keys.filter((key) => values[key] !== before[key]);
  const both = hers.some((key) => [before, values].every((other) => !same(other[key], after[key])) && !same(values[key], before[key]));
  return { over: both ? over : entry, values: both ? values : { ...after, ...Object.fromEntries(hers.map((key) => [key, values[key]])) } };
}
