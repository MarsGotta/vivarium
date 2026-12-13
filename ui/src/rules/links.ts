// Plain TypeScript, no framework: a prose written in Markdown as the pieces a screen shows, links as their text.

/** A piece of a paragraph: plain text, or the text of a link that names a branch of the work. */
export interface Piece {
  readonly text: string;
  /** The id of the branch the link points to, when it is one the work knows; null for plain text. */
  readonly branchId: string | null;
  /** Whether Markdown marks it strong (`**…**`) or emphasized (`*…*`, `_…_`): the marks themselves never show. */
  readonly bold: boolean;
  readonly italic: boolean;
}

// Paired emphasis marks become these private characters first, so that a mark may open before a link and close after it.
const BOLD_ON = '\uE000';
const BOLD_OFF = '\uE001';
const ITALIC_ON = '\uE002';
const ITALIC_OFF = '\uE003';
const BOLD = /\*\*(?=\S)([\s\S]+?)(?<=\S)\*\*/g;
const ITALIC = /(?<![\w*])[*_](?=[^\s*_])([\s\S]+?)(?<=[^\s*_])[*_](?![\w*])/g;

const LINK = /\[([^\]\n]*)\]\(\s*<?([^)\s>]*)>?(?:\s+"[^"]*")?\s*\)/g;

/** The branch id a link target names, or null: only an exact id of the work's own branches counts, never a path to follow. */
function branchOf(target: string, known: ReadonlySet<string>): string | null {
  const bare = target.split(/[#?]/, 1)[0] ?? '';
  let decoded = bare;
  try {
    decoded = decodeURIComponent(bare);
  } catch {
    // A target that does not decode is compared as it is.
  }
  const id = decoded.replace(/^(\.\/)+/, '');
  return known.has(id) ? id : null;
}

/** The pieces of a paragraph: every Markdown link shows its text, and opens a branch only when its target is one of `known`. */
export function piecesOf(paragraph: string, known: ReadonlySet<string>): Piece[] {
  const marked = paragraph
    .replace(BOLD, `${BOLD_ON}$1${BOLD_OFF}`)
    .replace(ITALIC, `${ITALIC_ON}$1${ITALIC_OFF}`);
  const pieces: Piece[] = [];
  const state = { bold: false, italic: false };
  const add = (text: string, branchId: string | null): void => {
    let run = '';
    const flush = (): void => {
      if (run !== '') pieces.push({ text: run, branchId, bold: state.bold, italic: state.italic });
      run = '';
    };
    for (const char of text) {
      if (char === BOLD_ON || char === BOLD_OFF || char === ITALIC_ON || char === ITALIC_OFF) {
        flush();
        if (char === BOLD_ON || char === BOLD_OFF) state.bold = char === BOLD_ON;
        else state.italic = char === ITALIC_ON;
      } else {
        run += char;
      }
    }
    flush();
  };
  let from = 0;
  for (const match of marked.matchAll(LINK)) {
    const [whole, label = '', target = ''] = match;
    if (match.index > from) add(marked.slice(from, match.index), null);
    const text = label.trim() === '' ? target : label;
    add(text, branchOf(target, known));
    from = match.index + whole.length;
  }
  if (from < marked.length) add(marked.slice(from), null);
  return pieces;
}
