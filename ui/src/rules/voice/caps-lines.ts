// Plain TypeScript, no framework: the lines of one scope of the author's caps as rows she edits, and the rows back as lines.
// A line she did not change comes back byte for byte; a line she changed is written in the form the file's own template uses;
// a line this does not read (a comment, a word it does not know) stays where it is and is never shown or dropped.

export type CapKind = 'sentence' | 'comparisons' | 'chained' | 'forbidden' | 'limit' | 'trait';

/** The kinds a row can have, in the order the select lists them. */
export const CAP_KINDS: readonly CapKind[] = ['sentence', 'comparisons', 'chained', 'forbidden', 'limit', 'trait'];

export type Dialect = '' | 'neutro' | 'peninsular' | 'rioplatense';

export const DIALECTS: readonly Dialect[] = ['', 'neutro', 'peninsular', 'rioplatense'];

/** One line of the scope: a cap she can edit (`kind`), the dialect, or a line left alone (`other`). */
export interface CapEntry {
  readonly id: number;
  readonly kind: CapKind | 'dialect' | 'other';
  /** The first field: a number, the forbidden forms, the limited word, the trait's name or the dialect. */
  readonly a: string;
  /** The second field: the most a limited word may appear, or the terms of a trait. */
  readonly b: string;
  /** The line as the file holds it; null for a line she added or changed. */
  readonly raw: string | null;
}

const WORD_OF: Readonly<Record<string, CapKind | 'dialect'>> = {
  'frase media': 'sentence',
  comparaciones: 'comparisons',
  'y encadenadas': 'chained',
  prohibido: 'forbidden',
  limite: 'limit',
  rasgo: 'trait',
  dialecto: 'dialect',
};

const LABEL_OF: Readonly<Record<CapKind | 'dialect', string>> = {
  sentence: 'Frase media',
  comparisons: 'Comparaciones',
  chained: 'Y encadenadas',
  forbidden: 'Prohibido',
  limit: 'Límite',
  trait: 'Rasgo',
  dialect: 'Dialecto',
};

const fold = (text: string): string => text.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();

/** Reads the text of a scope into entries, one for each of its lines, in the file's order. */
export function parseEntries(text: string): CapEntry[] {
  if (text.trim() === '') return [];
  // The text without its comments, line for line: the engine reads no cap inside one, so none is a row.
  const read = text.replace(/<!--[\s\S]*?-->/g, (comment) => comment.replace(/[^\n]/g, '')).split('\n');
  return text.split('\n').map((raw, id) => (read[id].trim() === '' ? untouched(id, raw) : entryOf(id, raw)));
}

const untouched = (id: number, raw: string): CapEntry => ({ id, kind: 'other', a: '', b: '', raw });

function entryOf(id: number, raw: string): CapEntry {
  const other = untouched(id, raw);
  const line = raw.trim().replace(/^[-*]+/, '').trim();
  const colon = line.indexOf(':');
  if (colon < 0) return other;
  const kind = WORD_OF[fold(line.slice(0, colon).trim())];
  const value = line.slice(colon + 1).trim();
  if (!kind) return other;
  if (kind === 'limit' || kind === 'trait') {
    const at = kind === 'limit' ? value.lastIndexOf('=') : value.indexOf('=');
    return at < 0 ? other : { id, kind, a: value.slice(0, at).trim(), b: value.slice(at + 1).trim(), raw };
  }
  return { id, kind, a: value, b: '', raw };
}

/** Whether a row says all it needs to be a line: a number, a word, a name with its terms. */
export function isComplete(entry: CapEntry): boolean {
  const a = entry.a.trim();
  const b = entry.b.trim();
  const number = /^\d+$/;
  const needs: Readonly<Record<CapEntry['kind'], boolean>> = {
    other: true,
    sentence: number.test(a),
    comparisons: number.test(a),
    chained: number.test(a),
    limit: a !== '' && number.test(b),
    trait: a !== '' && b !== '',
    forbidden: a !== '',
    dialect: a !== '',
  };
  return needs[entry.kind];
}

/** The line of one entry: as the file holds it when it was not touched, in the file's own form when it was. */
export function lineOf(entry: CapEntry): string {
  if (entry.raw !== null) return entry.raw;
  if (entry.kind === 'other') return '';
  const label = LABEL_OF[entry.kind];
  if (entry.kind === 'limit') return `- ${label}: ${entry.a.trim()} = ${entry.b.trim()}`;
  if (entry.kind === 'trait') return `- ${label}: ${entry.a.trim()} = ${entry.b.trim()}`;
  return `- ${label}: ${entry.a.trim()}`;
}

/** The text of the scope for the entries, in order: every line she did not touch, readable or not, and every complete row. */
export function textOf(entries: readonly CapEntry[]): string {
  return entries
    .filter((entry) => entry.raw !== null || isComplete(entry))
    .map(lineOf)
    .join('\n')
    .trim();
}

/** The entries with the one named replaced by its new fields; it is written afresh, no longer as the file had it. */
export function change(entries: readonly CapEntry[], id: number, fields: Partial<Pick<CapEntry, 'kind' | 'a' | 'b'>>): CapEntry[] {
  return entries.map((entry) => (entry.id === id ? { ...entry, ...fields, raw: null } : entry));
}

/** The entries without the one named. */
export function remove(entries: readonly CapEntry[], id: number): CapEntry[] {
  return entries.filter((entry) => entry.id !== id);
}

/** The entries with a new, empty row of `kind` at the end of the rows she edits. */
export function add(entries: readonly CapEntry[], kind: CapKind): CapEntry[] {
  const id = entries.reduce((most, entry) => Math.max(most, entry.id), -1) + 1;
  return [...entries, { id, kind, a: '', b: '', raw: null }];
}

/** The dialect the scope names, or none. */
export function dialectOf(entries: readonly CapEntry[]): Dialect {
  const found = [...entries].reverse().find((entry) => entry.kind === 'dialect');
  const word = fold(found?.a ?? '');
  return word === 'neutral' ? 'neutro' : (DIALECTS.find((dialect) => dialect === word) ?? '');
}

/** The entries with the dialect set to `dialect` (the line is added, rewritten or taken away). */
export function withDialect(entries: readonly CapEntry[], dialect: Dialect): CapEntry[] {
  if (dialectOf(entries) === dialect && entries.filter((entry) => entry.kind === 'dialect').length <= 1) return [...entries];
  const others = entries.filter((entry) => entry.kind !== 'dialect');
  if (dialect === '') return others;
  const id = entries.reduce((most, entry) => Math.max(most, entry.id), -1) + 1;
  return [...others, { id, kind: 'dialect', a: dialect, b: '', raw: null }];
}
