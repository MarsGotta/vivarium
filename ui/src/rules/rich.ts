// Plain TypeScript, no framework: headings, lists, quotes, tables and code blocks between the engine's
// payload and the editor's document. The editor never parses or writes Markdown; the engine does.
import type { RichAlign, RichBlock, RichItem, Run } from '../engine/bindings';

export type MarkName = 'bold' | 'italic' | 'strike' | 'code' | 'link';

export interface MarkJson {
  type: MarkName;
  attrs?: { href: string };
}

export interface NodeJson {
  type: string;
  attrs?: Record<string, unknown>;
  content?: NodeJson[];
  text?: string;
  marks?: MarkJson[];
}

export const HEADING = 'heading';
export const BULLET_LIST = 'bulletList';
export const ORDERED_LIST = 'orderedList';
export const TASK_LIST = 'taskList';
export const LIST_ITEM = 'listItem';
export const TASK_ITEM = 'taskItem';
export const QUOTE = 'blockquote';
export const TABLE = 'table';
export const TABLE_ROW = 'tableRow';
export const TABLE_CELL = 'tableCell';
export const TABLE_HEADER = 'tableHeader';
export const CODE_BLOCK = 'codeBlock';
/** The block types that are rich blocks when they stand at the top of the document. */
export const RICH_TYPES: ReadonlySet<string> = new Set([HEADING, BULLET_LIST, ORDERED_LIST, TASK_LIST, QUOTE, TABLE, CODE_BLOCK]);

export function marksOf(run: Run): MarkJson[] {
  const marks: MarkJson[] = [];
  if (run.bold) marks.push({ type: 'bold' });
  if (run.italic) marks.push({ type: 'italic' });
  if (run.strike) marks.push({ type: 'strike' });
  if (run.code) marks.push({ type: 'code' });
  if (run.link) marks.push({ type: 'link', attrs: { href: run.link } });
  return marks;
}

export function textNodes(runs: readonly Run[]): NodeJson[] {
  return runs
    .filter((run) => run.text.length > 0)
    .map((run) => {
      const marks = marksOf(run);
      return marks.length ? { type: 'text', text: run.text, marks } : { type: 'text', text: run.text };
    });
}

function inline(type: string, runs: readonly Run[], attrs?: Record<string, unknown>): NodeJson {
  const content = textNodes(runs);
  const node: NodeJson = attrs ? { type, attrs } : { type };
  return content.length ? { ...node, content } : node;
}

function itemJson(item: RichItem, task: boolean): NodeJson {
  const content = item.content.map(richJson);
  return task ? { type: TASK_ITEM, attrs: { checked: item.checked === true }, content } : { type: LIST_ITEM, content };
}

function cellRow(cells: readonly (readonly Run[])[], header: boolean): NodeJson {
  const type = header ? TABLE_HEADER : TABLE_CELL;
  return { type: TABLE_ROW, content: cells.map((runs) => ({ type, content: [inline('paragraph', runs)] })) };
}

function listJson(block: Extract<RichBlock, { type: 'list' }>): NodeJson {
  const task = block.list === 'task';
  const content = block.items.map((item) => itemJson(item, task));
  if (task) return { type: TASK_LIST, content };
  if (block.list === 'ordered') return { type: ORDERED_LIST, attrs: { start: block.start }, content };
  return { type: BULLET_LIST, content };
}

/** The editor's node for a block the engine sent. */
export function richJson(block: RichBlock): NodeJson {
  switch (block.type) {
    case 'paragraph':
      return inline('paragraph', block.runs);
    case 'heading':
      return inline(HEADING, block.runs, { level: block.level });
    case 'list':
      return listJson(block);
    case 'quote':
      return { type: QUOTE, content: block.content.map(richJson) };
    case 'table':
      return {
        type: TABLE,
        attrs: { align: block.align },
        content: [cellRow(block.header, true), ...block.rows.map((row) => cellRow(row, false))],
      };
    case 'code': {
      const node: NodeJson = { type: CODE_BLOCK, attrs: { language: block.info || null } };
      return block.text ? { ...node, content: [{ type: 'text', text: block.text }] } : node;
    }
  }
}

function hasMark(node: NodeJson, name: MarkName): boolean {
  return (node.marks ?? []).some((mark) => mark.type === name);
}

/** The runs of a block of inline content: its text nodes with their marks. */
export function runsOf(parent: NodeJson): Run[] {
  return (parent.content ?? [])
    .filter((child) => child.type === 'text' && typeof child.text === 'string')
    .map((child) => ({
      text: child.text ?? '',
      bold: hasMark(child, 'bold'),
      italic: hasMark(child, 'italic'),
      strike: hasMark(child, 'strike'),
      code: hasMark(child, 'code'),
      link: (child.marks ?? []).find((mark) => mark.type === 'link')?.attrs?.href ?? null,
    }));
}

function itemOf(node: NodeJson): RichItem {
  const checked = node.type === TASK_ITEM ? node.attrs?.['checked'] === true : null;
  return { checked, content: (node.content ?? []).map(richBlockOf).filter((block): block is RichBlock => block !== null) };
}

function alignsOf(node: NodeJson, width: number): RichAlign[] {
  const given = node.attrs?.['align'];
  const list = Array.isArray(given) ? (given as RichAlign[]) : [];
  return Array.from({ length: width }, (_, at) => list[at] ?? 'none');
}

function cellRuns(cell: NodeJson): Run[] {
  return (cell.content ?? []).flatMap((child) => runsOf(child));
}

function tableOf(node: NodeJson): RichBlock {
  const rows = (node.content ?? []).map((row) => (row.content ?? []).map(cellRuns));
  const [header = [], ...body] = rows;
  const width = header.length;
  const fit = (row: Run[][]): Run[][] => Array.from({ length: width }, (_, at) => row[at] ?? []);
  return { type: 'table', align: alignsOf(node, width), header, rows: body.map(fit) };
}

function listOf(node: NodeJson): RichBlock {
  const items = (node.content ?? []).map(itemOf);
  if (node.type === TASK_LIST) return { type: 'list', list: 'task', start: 1, items };
  if (node.type === ORDERED_LIST) {
    const start = node.attrs?.['start'];
    return { type: 'list', list: 'ordered', start: typeof start === 'number' ? start : 1, items };
  }
  return { type: 'list', list: 'bullet', start: 1, items };
}

function headingOf(node: NodeJson): RichBlock {
  const level = node.attrs?.['level'];
  return { type: 'heading', level: typeof level === 'number' ? level : 1, runs: runsOf(node) };
}

function quoteOf(node: NodeJson): RichBlock {
  return { type: 'quote', content: (node.content ?? []).map(richBlockOf).filter((block): block is RichBlock => block !== null) };
}

function codeOf(node: NodeJson): RichBlock {
  const info = node.attrs?.['language'];
  return { type: 'code', info: typeof info === 'string' ? info : '', text: (node.content ?? []).map((child) => child.text ?? '').join('') };
}

const READERS: Readonly<Record<string, (node: NodeJson) => RichBlock>> = {
  paragraph: (node) => ({ type: 'paragraph', runs: runsOf(node) }),
  [HEADING]: headingOf,
  [BULLET_LIST]: listOf,
  [ORDERED_LIST]: listOf,
  [TASK_LIST]: listOf,
  [QUOTE]: quoteOf,
  [TABLE]: tableOf,
  [CODE_BLOCK]: codeOf,
};

/** The payload block for a node of the editor, or nothing when the node is not one the engine knows. */
export function richBlockOf(node: NodeJson): RichBlock | null {
  return READERS[node.type]?.(node) ?? null;
}

/** The text a rich block shows, with its parts joined by line breaks. */
export function richText(block: RichBlock): string {
  switch (block.type) {
    case 'paragraph':
    case 'heading':
      return block.runs.map((run) => run.text).join('');
    case 'list':
      return block.items.map((item) => item.content.map(richText).join('\n')).join('\n');
    case 'quote':
      return block.content.map(richText).join('\n');
    case 'table':
      return [block.header, ...block.rows].map((row) => row.map((cell) => cell.map((run) => run.text).join('')).join('\t')).join('\n');
    case 'code':
      return block.text;
  }
}

/** The words a rich block shows as the engine reads them for names: one line for each text it holds (a heading, a paragraph of an item or a quote, a cell), code left out. */
export function richWords(block: RichBlock): string {
  return wordLines(block).join('\n');
}

function wordLines(block: RichBlock): string[] {
  const words = (runs: readonly Run[]): string => runs.map((run) => run.text).join('');
  switch (block.type) {
    case 'paragraph':
    case 'heading':
      return [words(block.runs)];
    case 'list':
      return block.items.flatMap((item) => item.content.flatMap(wordLines));
    case 'quote':
      return block.content.flatMap(wordLines);
    case 'table':
      return [block.header, ...block.rows].flatMap((row) => row.map(words));
    case 'code':
      return [];
  }
}
