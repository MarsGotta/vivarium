// Plain TypeScript, no framework: a prose written in Markdown as the pieces a screen shows, links as their text.

/** A piece of a paragraph: plain text, or the text of a link that names a branch of the work. */
export interface Piece {
  readonly text: string;
  /** The id of the branch the link points to, when it is one the work knows; null for plain text. */
  readonly branchId: string | null;
}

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
  const pieces: Piece[] = [];
  let from = 0;
  for (const match of paragraph.matchAll(LINK)) {
    const [whole, label = '', target = ''] = match;
    if (match.index > from) pieces.push({ text: paragraph.slice(from, match.index), branchId: null });
    const text = label.trim() === '' ? target : label;
    pieces.push({ text, branchId: branchOf(target, known) });
    from = match.index + whole.length;
  }
  if (from < paragraph.length) pieces.push({ text: paragraph.slice(from), branchId: null });
  return pieces;
}
