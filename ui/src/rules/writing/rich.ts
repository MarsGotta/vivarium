// Plain TypeScript, no framework: headings, lists, quotes, tables and code blocks between the engine's
// payload and the editor's document. The editor never parses or writes Markdown; the engine does.
import type { RichAlign, RichBlock, RichItem, Run } from '../../engine/bindings';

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
/** A stanza of verse: one line of its text for each verse. */
export const VERSE = 'verseBlock';
/** A folding block: a line that stays in sight and what it folds away. */
export const DETAILS = 'details';
export const DETAILS_SUMMARY = 'detailsSummary';
export const DETAILS_CONTENT = 'detailsContent';
/** A fence that Vivarium draws: a view of the roots, a chart, a diagram or a form. Its text is the file's own. */
export const DRAWN = 'drawnBlock';
/** The block types that are rich blocks when they stand at the top of the document. */
export const RICH_TYPES: ReadonlySet<string> = new Set([HEADING, BULLET_LIST, ORDERED_LIST, TASK_LIST, QUOTE, TABLE, CODE_BLOCK, DETAILS, DRAWN, VERSE]);

/** What a fence says after its accents when it is one that Vivarium draws. */
export type DrawnKind = 'vista' | 'grafica' | 'mermaid' | 'ficha';

const DRAWN_KINDS: ReadonlySet<string> = new Set<DrawnKind>(['vista', 'grafica', 'mermaid', 'ficha']);

/** The kind of drawn block a fence is, by its first word; null for a fence that is only code. */
export function drawnKind(info: string): DrawnKind | null {
  const word = info.trim().split(/\s/, 1)[0]?.toLowerCase() ?? '';
  return DRAWN_KINDS.has(word) ? (word as DrawnKind) : null;
}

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

/** A fence: one Vivarium draws, or code as it is written. */
function codeJson(block: Extract<RichBlock, { type: 'code' }>): NodeJson {
  if (drawnKind(block.info)) return { type: DRAWN, attrs: { info: block.info, text: block.text } };
  const node: NodeJson = { type: CODE_BLOCK, attrs: { language: block.info || null } };
  return block.text ? { ...node, content: [{ type: 'text', text: block.text }] } : node;
}

/** What a folding block folds away. One that folds nothing yet keeps an empty line, where she can write it. */
function foldedJson(content: readonly RichBlock[]): NodeJson[] {
  return content.length ? content.map(richJson) : [{ type: 'paragraph' }];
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
      return { type: QUOTE, attrs: { notice: block.notice }, content: block.content.map(richJson) };
    case 'details':
      return { type: DETAILS, content: [inline(DETAILS_SUMMARY, block.summary), { type: DETAILS_CONTENT, content: foldedJson(block.content) }] };
    case 'table':
      return {
        type: TABLE,
        attrs: { align: block.align },
        content: [cellRow(block.header, true), ...block.rows.map((row) => cellRow(row, false))],
      };
    case 'code':
      return codeJson(block);
    case 'verse':
      return inline(VERSE, block.runs);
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
  return { checked, content: blocksIn(node) };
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

/** The highest number a file can give an item: a longer one is read as text. */
const LAST_NUMBER = 999_999_999;

/** The number a list starts at. One pasted from a page may bring none, or one a file cannot hold: it starts at 1. */
function startOf(node: NodeJson): number {
  const start = node.attrs?.['start'];
  return typeof start === 'number' && start >= 0 && start <= LAST_NUMBER ? start : 1;
}

function listOf(node: NodeJson): RichBlock {
  const items = (node.content ?? []).map(itemOf);
  if (node.type === TASK_LIST) return { type: 'list', list: 'task', start: 1, items };
  if (node.type === ORDERED_LIST) return { type: 'list', list: 'ordered', start: startOf(node), items };
  return { type: 'list', list: 'bullet', start: 1, items };
}

function headingOf(node: NodeJson): RichBlock {
  const level = node.attrs?.['level'];
  return { type: 'heading', level: typeof level === 'number' ? level : 1, runs: runsOf(node) };
}

function blocksIn(node: NodeJson | undefined): RichBlock[] {
  return (node?.content ?? []).map(richBlockOf).filter((block): block is RichBlock => block !== null);
}

function quoteOf(node: NodeJson): RichBlock {
  const notice = node.attrs?.['notice'];
  return { type: 'quote', notice: typeof notice === 'string' ? notice : null, content: blocksIn(node) };
}

function detailsOf(node: NodeJson): RichBlock {
  const [summary, content] = node.content ?? [];
  const folded = blocksIn(content);
  const [only] = folded;
  // The empty line it is given to write in is not in the file.
  const nothing = folded.length === 1 && only?.type === 'paragraph' && only.runs.length === 0;
  return { type: 'details', summary: summary ? runsOf(summary) : [], content: nothing ? [] : folded };
}

function drawnOf(node: NodeJson): RichBlock {
  return { type: 'code', info: String(node.attrs?.['info'] ?? ''), text: String(node.attrs?.['text'] ?? '') };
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
  [DETAILS]: detailsOf,
  [DRAWN]: drawnOf,
  [VERSE]: (node) => ({ type: 'verse', runs: runsOf(node) }),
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
    case 'verse':
      return block.runs.map((run) => run.text).join('');
    case 'list':
      return block.items.map((item) => item.content.map(richText).join('\n')).join('\n');
    case 'quote':
      return block.content.map(richText).join('\n');
    case 'details':
      return [block.summary.map((run) => run.text).join(''), ...block.content.map(richText)].join('\n');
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
    case 'verse':
      return [words(block.runs)];
    case 'list':
      return block.items.flatMap((item) => item.content.flatMap(wordLines));
    case 'quote':
      return block.content.flatMap(wordLines);
    case 'details':
      return [words(block.summary), ...block.content.flatMap(wordLines)];
    case 'table':
      return [block.header, ...block.rows].flatMap((row) => row.map(words));
    case 'code':
      return [];
  }
}
