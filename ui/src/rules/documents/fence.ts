// Plain TypeScript, no framework: the words of a fence Vivarium draws (P20), read and written line by line. A line the author
// did not change is never rewritten, and a line nothing here understands stays where it is.

const FIELD = /^([a-z]+):([ \t]*)(.*?)(\r?)$/;
const ROW = /^([ \t]+)(.*):([ \t]*)([^:]*?)(\r?)$/;
const PAIR = /^([^:\n]*):([ \t]*)(.*?)(\r?)$/;

const blank = (line: string): boolean => line.trim() === '';

/** The line `key: …` of the fence, at the left edge; -1 when there is none. */
function lineOf(lines: readonly string[], key: string): number {
  return lines.findIndex((line) => FIELD.exec(line)?.[1] === key);
}

/** What the line `key:` says, without the spaces around it; null when the fence has none. */
export function fieldOf(text: string, key: string): string | null {
  const lines = text.split('\n');
  const found = FIELD.exec(lines[lineOf(lines, key)] ?? '');
  return found ? found[3]!.trim() : null;
}

/** Where a line added at the end of the fence goes: before the empty lines that close it. */
function end(lines: readonly string[]): number {
  let at = lines.length;
  while (at > 0 && blank(lines[at - 1]!)) at -= 1;
  return at;
}

/** The fence with `key:` saying `value`: only that line changes, or one is added. */
export function withField(text: string, key: string, value: string): string {
  const lines = text.split('\n');
  const at = lineOf(lines, key);
  const found = FIELD.exec(lines[at] ?? '');
  if (found) lines[at] = `${key}:${found[2] || ' '}${value}${found[4]!}`;
  else lines.splice(end(lines), 0, `${key}: ${value}`);
  return lines.join('\n');
}

/** One `name: value` line of the fence, by where it stands. */
export interface Row {
  readonly line: number;
  readonly name: string;
  readonly value: string;
}

export const CHART_KINDS = ['barras', 'horizontal', 'lineas', 'anillo', 'cifra'] as const;
export type ChartKind = (typeof CHART_KINDS)[number];

export interface Chart {
  readonly kind: ChartKind;
  readonly title: string;
  /** The rows of `datos:`, in their order. */
  readonly rows: readonly Row[];
  /** Whether a line says something the chart cannot show. */
  readonly unread: boolean;
}

const chartKind = (word: string | null): ChartKind | null => CHART_KINDS.find((kind) => kind === word) ?? null;

const KEYS: Readonly<Record<'chart' | 'cifra', ReadonlySet<string>>> = { chart: new Set(['tipo', 'titulo', 'datos']), cifra: new Set(['tipo', 'valor', 'texto']) };

/** The chart or figure a `grafica` fence holds; null when it names no kind this draws. */
export function chartOf(text: string): Chart | null {
  const kind = chartKind(fieldOf(text, 'tipo'));
  if (!kind) return null;
  const keys = KEYS[kind === 'cifra' ? 'cifra' : 'chart'];
  const rows: Row[] = [];
  let inData = false;
  let unread = false;
  text.split('\n').forEach((line, at) => {
    const row = inData ? ROW.exec(line) : null;
    if (row) {
      rows.push({ line: at, name: row[2]!.trim(), value: row[4]!.trim() });
      return;
    }
    const field = FIELD.exec(line);
    if (field && keys.has(field[1]!)) inData = field[1] === 'datos';
    else unread ||= !blank(line);
  });
  return { kind, title: fieldOf(text, 'titulo') ?? '', rows, unread: unread || rows.some((row) => row.value !== '' && numberOf(row.value) === null) };
}

/** A number as it is written by hand, with a comma or a point for its decimals; null when it is not one. */
export function numberOf(value: string): number | null {
  return /^-?\d+([.,]\d+)?$/.test(value) ? Number(value.replace(',', '.')) : null;
}

/** The rows a chart draws: those with a name and a number. */
export function pointsOf(chart: Chart): { name: string; value: number }[] {
  return chart.rows.flatMap((row) => {
    const value = numberOf(row.value);
    return value === null || !row.name ? [] : [{ name: row.name, value }];
  });
}

/** The number a figure says and what follows it («17», «17 %»); null when it does not open with a number. */
export function figureOf(value: string): { value: number; unit: string } | null {
  const found = /^(-?\d+(?:[.,]\d+)?)([^\d].*)?$/.exec(value);
  return found ? { value: Number(found[1]!.replace(',', '.')), unit: found[2] ?? '' } : null;
}

/** The fence with a row of `datos:` saying `name: value`: that line only, or a new one after the last row. */
export function withDataRow(text: string, line: number | null, name: string, value: string): string {
  const lines = text.split('\n');
  const found = line === null ? null : ROW.exec(lines[line] ?? '');
  if (found) {
    lines[line!] = `${found[1]!}${name}:${found[3] || (value ? ' ' : '')}${value}${found[5]!}`;
    return lines.join('\n');
  }
  const data = lineOf(lines, 'datos');
  if (data < 0) lines.splice(end(lines), 0, 'datos:', `  ${name}: ${value}`);
  else {
    let at = data + 1;
    while (at < lines.length && ROW.test(lines[at]!)) at += 1;
    lines.splice(at, 0, `  ${name}: ${value}`);
  }
  // A fence that ends without a line break ends without one still.
  return lines.join('\n');
}

export function withoutLine(text: string, line: number): string {
  return text.split('\n').filter((_, at) => at !== line).join('\n');
}

export interface Form {
  readonly rows: readonly Row[];
  /** The lines that are no `campo: valor`, to be shown as they are. */
  readonly unread: readonly string[];
}

/** The fields of a `ficha` fence. A name ends at the first colon, so a value may hold hours and addresses. */
export function formOf(text: string): Form {
  const rows: Row[] = [];
  const unread: string[] = [];
  text.split('\n').forEach((line, at) => {
    if (blank(line)) return;
    const pair = /^[ \t]*-/.test(line) ? null : PAIR.exec(line);
    if (pair && pair[1]!.trim()) rows.push({ line: at, name: pair[1]!.trim(), value: pair[3]!.trim() });
    else unread.push(line);
  });
  return { rows, unread };
}

/** The fence with a field saying `name: value`: that line only, or a new one at the end. */
export function withFormRow(text: string, line: number | null, name: string, value: string): string {
  const lines = text.split('\n');
  const found = line === null ? null : PAIR.exec(lines[line] ?? '');
  if (found) lines[line!] = `${name}:${found[2] || (value ? ' ' : '')}${value}${found[4]!}`;
  else if (end(lines) === 0) return `${name}: ${value}`;
  else lines.splice(end(lines), 0, `${name}: ${value}`);
  return lines.join('\n');
}

export const VIEW_FORMS = ['tabla', 'tablero', 'galeria', 'calendario'] as const;
export type ViewForm = (typeof VIEW_FORMS)[number];

export interface RootsViewFence {
  /** The word the file names the type with. */
  readonly roots: string;
  readonly form: ViewForm;
}

const plain = (word: string): string => word.normalize('NFD').replace(/\p{M}/gu, '').trim().toLowerCase();

/** The view a `vista` fence asks for; null when it says more, or something else, than a type and a form this draws. */
export function rootsViewOf(text: string): RootsViewFence | null {
  const roots = fieldOf(text, 'raices');
  const written = fieldOf(text, 'forma');
  const form = VIEW_FORMS.find((candidate) => candidate === plain(written ?? 'tabla'));
  const other = text.split('\n').some((line) => !blank(line) && !['raices', 'forma'].includes(FIELD.exec(line)?.[1] ?? ''));
  return roots && form && !other ? { roots, form } : null;
}

/** The type a word names, by its plural, its name or its id, whatever the case and the accents. */
export function typeNamed<T extends { id: string; label: string; plural: string }>(types: readonly T[], word: string): T | null {
  const wanted = plain(word);
  const by = (read: (type: T) => string): T | undefined => types.find((type) => plain(read(type)) === wanted);
  return by((type) => type.plural) ?? by((type) => type.label) ?? by((type) => type.id) ?? null;
}
