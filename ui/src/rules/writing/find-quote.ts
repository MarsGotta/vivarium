// Where words an answer quotes are in the text on screen. The quote comes as the saved file has it, with its
// Markdown and its line breaks; the editor holds the words alone. Both are read as words separated by one space.

/** A block of the editor and the span of its words that holds the quote. */
export interface QuoteSpot {
  index: number;
  start: number;
  end: number;
}

/** A text read as the comparison reads it, with where each of its characters stands in the original. */
interface Flat {
  text: string;
  at: number[];
}

function flatten(words: string): Flat {
  let text = '';
  const at: number[] = [];
  for (let index = 0; index < words.length; index += 1) {
    const unit = words[index] ?? '';
    const space = /\s/.test(unit);
    if (space && (text === '' || text.endsWith(' '))) continue;
    text += space ? ' ' : unit;
    at.push(index);
  }
  return { text, at };
}

/** The quote without the marks the file writes and the editor draws: links, emphasis, headings, lists and quotes. */
function bare(quote: string): string {
  return flatten(quote
    .replace(/^[ \t]*(?:#{1,6}|>|[-*+]|\d+\.)[ \t]+/gm, '')
    .replace(/\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/\*\*|__|~~|`/g, '')
    .replace(/(?<![\p{L}\p{N}])[*_]|[*_](?![\p{L}\p{N}])/gu, '')).text.trim();
}

function spotIn(block: string, wanted: string): { start: number; end: number } | null {
  const flat = flatten(block);
  const from = flat.text.indexOf(wanted);
  if (from < 0) return null;
  const start = flat.at[from];
  const end = flat.at[from + wanted.length - 1];
  return start === undefined || end === undefined ? null : { start, end: end + 1 };
}

function firstSpot(blocks: readonly (string | null)[], wanted: string): QuoteSpot | null {
  if (!wanted) return null;
  for (const [index, block] of blocks.entries()) {
    const spot = block === null ? null : spotIn(block, wanted);
    if (spot) return { index, ...spot };
  }
  return null;
}

/**
 * The first block that holds the quote; a quote that runs over several paragraphs is found by its first one.
 * `blocks` has one entry for each block of the editor, null for a block whose words cannot be selected.
 */
export function findQuote(blocks: readonly (string | null)[], quote: string): QuoteSpot | null {
  const paragraphs = quote.split(/\n\s*\n/);
  return firstSpot(blocks, bare(quote)) ?? (paragraphs.length > 1 ? firstSpot(blocks, bare(paragraphs[0] ?? '')) : null);
}
