// Plain TypeScript, no framework: a text written in Markdown as the blocks a screen shows. Headings, lists, quotes and rules
// are drawn as such, emphasis as emphasis and a link as its words: the marks (`**`, `#`, `[]()`) never reach the screen. Days
// written `2026-12-13` are said in short Spanish. The one reader every list, panel and note uses (the resume card too).
import { piecesOf, type Piece } from './links';
import { spanishDays } from './dates';

/** A block of a text as it is shown. */
export type MarkdownBlock =
  | { readonly kind: 'heading'; readonly level: number; readonly pieces: Piece[] }
  | { readonly kind: 'paragraph'; readonly pieces: Piece[] }
  | { readonly kind: 'quote'; readonly pieces: Piece[] }
  | { readonly kind: 'list'; readonly ordered: boolean; readonly items: Piece[][] }
  | { readonly kind: 'rule' };

const HEADING = /^\s{0,3}(#{1,6})\s+(.*?)\s*#*\s*$/;
const BULLET = /^\s{0,3}(?:[-*+])\s+(?:\[[ xX]\]\s+)?(.*)$/;
const ORDERED = /^\s{0,3}\d+[.)]\s+(.*)$/;
const QUOTE = /^\s{0,3}>\s?(.*)$/;
const RULE = /^\s{0,3}(?:-{3,}|\*{3,}|_{3,})\s*$/;
const FENCE = /^\s{0,3}(?:`{3,}|~{3,})/;
const TABLE_RULE = /^\s*\|?\s*:?-{2,}:?\s*(?:\|\s*:?-{2,}:?\s*)*\|?\s*$/;

/** The words of a line with the marks that do not need a block taken out: code ticks, strikethrough, escapes, comments. */
function tidy(line: string): string {
  return spanishDays(line
    .replace(/<!--[\s\S]*?-->/g, '')
    .replace(/`+([^`]*)`+/g, '$1')
    .replace(/~~(.+?)~~/g, '$1')
    .replace(/\\([\\`*_{}[\]()#+\-.!>~|])/g, '$1'));
}

function piecesOfLine(line: string, known: ReadonlySet<string>): Piece[] {
  return piecesOf(tidy(line).trim(), known);
}

/** A table row as the cells it holds, said one after the other: a screen of notes is not the place for a grid. */
function tableLine(line: string): string {
  return line.trim().replace(/^\||\|$/g, '').split('|').map((cell) => cell.trim()).filter(Boolean).join(' · ');
}

interface Reading {
  readonly blocks: MarkdownBlock[];
  paragraph: string[];
  list: { ordered: boolean; items: string[] } | null;
  quote: string[];
}

function flush(reading: Reading, known: ReadonlySet<string>): void {
  if (reading.paragraph.length) reading.blocks.push({ kind: 'paragraph', pieces: piecesOfLine(reading.paragraph.join(' '), known) });
  if (reading.list) reading.blocks.push({ kind: 'list', ordered: reading.list.ordered, items: reading.list.items.map((item) => piecesOfLine(item, known)) });
  if (reading.quote.length) reading.blocks.push({ kind: 'quote', pieces: piecesOfLine(reading.quote.join(' '), known) });
  reading.paragraph = [];
  reading.list = null;
  reading.quote = [];
}

function addItem(reading: Reading, ordered: boolean, text: string, known: ReadonlySet<string>): void {
  if (reading.list?.ordered !== ordered) {
    flush(reading, known);
    reading.list = { ordered, items: [] };
  }
  reading.list?.items.push(text);
}

/** The line as a block of its own (a rule or a heading), closing what was being read; false when it is not one. */
function readBlock(reading: Reading, line: string, known: ReadonlySet<string>): boolean {
  const heading = HEADING.exec(line);
  if (!RULE.test(line) && !heading) return false;
  flush(reading, known);
  reading.blocks.push(heading ? { kind: 'heading', level: heading[1]?.length ?? 1, pieces: piecesOfLine(heading[2] ?? '', known) } : { kind: 'rule' });
  return true;
}

/** The line as an item of a list; false when it is not one. */
function readItem(reading: Reading, line: string, known: ReadonlySet<string>): boolean {
  const bullet = BULLET.exec(line);
  const ordered = ORDERED.exec(line);
  const text = bullet?.[1] ?? ordered?.[1];
  if (text === undefined) return false;
  addItem(reading, ordered !== null && bullet === null, text, known);
  return true;
}

/** A line of running text: a quote, a continued item or a line of a paragraph. */
function readText(reading: Reading, line: string, known: ReadonlySet<string>): void {
  const quote = QUOTE.exec(line);
  if (quote) {
    if (reading.paragraph.length || reading.list) flush(reading, known);
    reading.quote.push(quote[1] ?? '');
  } else if (reading.list && /^\s+\S/.test(line)) {
    reading.list.items[reading.list.items.length - 1] += ` ${line.trim()}`;
  } else {
    if (reading.quote.length || reading.list) flush(reading, known);
    reading.paragraph.push(line.includes('|') ? tableLine(line) : line);
  }
}

/** One line of the text, added to what is being read or closing it. */
function readLine(reading: Reading, line: string, known: ReadonlySet<string>): void {
  if (line.trim() === '') flush(reading, known);
  else if (TABLE_RULE.test(line) && line.includes('-')) return;
  else if (!readBlock(reading, line, known) && !readItem(reading, line, known)) readText(reading, line, known);
}

/** The blocks of a text in Markdown; `known` holds the ids of the branches a link may open (none: a link shows its words). */
export function markdownBlocks(markdown: string, known: ReadonlySet<string> = new Set()): MarkdownBlock[] {
  const reading: Reading = { blocks: [], paragraph: [], list: null, quote: [] };
  let fenced = false;
  for (const line of markdown.replace(/\r\n?/g, '\n').split('\n')) {
    if (FENCE.test(line)) {
      flush(reading, known);
      fenced = !fenced;
    } else if (fenced) reading.paragraph.push(line.trim());
    else readLine(reading, line, known);
  }
  flush(reading, known);
  return reading.blocks;
}

/** The words of a text with every mark taken out and its days in short Spanish, as one line: for a row that shows a stretch of it. */
export function markdownLine(markdown: string): string {
  return markdownBlocks(markdown)
    .map((block) => {
      if (block.kind === 'rule') return '';
      const pieces = block.kind === 'list' ? block.items.flat() : block.pieces;
      return pieces.map((piece) => piece.text).join('');
    })
    .filter(Boolean)
    .join(' ')
    .replace(/\s+/g, ' ')
    .trim();
}
