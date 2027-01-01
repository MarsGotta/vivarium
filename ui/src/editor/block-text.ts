// The words a block shows, as the engine reads them for mentions, norm slips and comments: a paragraph or
// a heading is its own text; a list, a quote or a table is its texts (each paragraph of an item or a quote,
// each cell) one after the other, joined by one line break. Offsets are UTF-16 code units of that text, the
// engine's unit. The one place that turns such an offset into a position of the document and back.
import type { Node as ProseNode } from '@tiptap/pm/model';
import { PARAGRAPH } from '../rules/writing/blocks';
import { BULLET_LIST, CODE_BLOCK, DETAILS, HEADING, ORDERED_LIST, QUOTE, TABLE, TASK_LIST } from '../rules/writing/rich';

/** The top-level blocks that hold more than one text. */
const CONTAINERS: ReadonlySet<string> = new Set([BULLET_LIST, ORDERED_LIST, TASK_LIST, QUOTE, TABLE, DETAILS]);

/** One text of a block: where it starts in the block's words and in the document, and how long it is. */
export interface Line {
  /** Offset of its first character in the block's words. */
  readonly at: number;
  /** Position of its first character, counted from the start of the block. */
  readonly from: number;
  readonly length: number;
}

export interface BlockWords {
  readonly text: string;
  readonly lines: readonly Line[];
}

/** Whether a top-level node holds words that are marked: a paragraph, a heading, a list, a quote, a table or a folding block. Code and read-only blocks do not. */
export function hasWords(node: ProseNode): boolean {
  const name = node.type.name;
  return name === PARAGRAPH || name === HEADING || CONTAINERS.has(name);
}

/** Kept for as long as the block is the same node: a typing pause reads only the blocks that changed. */
const WORDS = new WeakMap<ProseNode, BlockWords>();

/** The words of a top-level block. */
export function wordsOf(node: ProseNode): BlockWords {
  let words = WORDS.get(node);
  if (!words) {
    words = readWords(node);
    WORDS.set(node, words);
  }
  return words;
}

function readWords(node: ProseNode): BlockWords {
  if (node.isTextblock) return { text: node.textContent, lines: [{ at: 0, from: 1, length: node.textContent.length }] };
  let text = '';
  const lines: Line[] = [];
  node.descendants((child, offset) => {
    if (child.type.name === CODE_BLOCK) return false;
    if (!child.isTextblock) return true;
    if (lines.length) text += '\n';
    lines.push({ at: text.length, from: offset + 2, length: child.textContent.length });
    text += child.textContent;
    return false;
  });
  return { text, lines };
}

/** The position of the document an offset of a block's words stands at; an offset past the end of a text is the end of it. */
export function positionOfOffset(node: ProseNode, pos: number, offset: number): number {
  const { lines } = wordsOf(node);
  const line = lines.filter((candidate) => candidate.at <= offset).at(-1) ?? lines[0];
  if (!line) return pos + 1;
  return pos + line.from + Math.min(offset - line.at, line.length);
}

/**
 * The offset of a block's words a position of the document stands at. A position between two texts, which is no
 * place in the words, is the start of the next text for the start of a range and the end of the one before for its end.
 */
export function offsetOfPosition(node: ProseNode, pos: number, position: number, side: 'start' | 'end'): number {
  const { lines, text } = wordsOf(node);
  let before = 0;
  for (const line of lines) {
    const start = pos + line.from;
    if (position < start) return side === 'start' ? line.at : before;
    if (position <= start + line.length) return line.at + (position - start);
    before = line.at + line.length;
  }
  return text.length;
}
