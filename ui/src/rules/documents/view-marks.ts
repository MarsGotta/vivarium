// What a proposal for one paragraph changes, drawn over its exact old and new raw text: the words and signs
// both share, what only the old text has (red) and what only the new one has (green). Plain TypeScript, no
// Angular: the card that shows a proposal of «Preparar para la vista» only draws these pieces.

/** A run of a paragraph's raw text in a change: shared by both texts, only in the old one, or only in the new one. */
export interface ChangePiece {
  readonly text: string;
  readonly kind: 'same' | 'removed' | 'added';
}

/** The old and the new raw text of a paragraph, each cut into pieces. Joined, each side gives its text back exactly. */
export interface ParagraphChange {
  readonly before: readonly ChangePiece[];
  readonly after: readonly ChangePiece[];
}

/** Beyond this many token pairs the comparison keeps only what both texts share at their start and end. */
const MOST_PAIRS = 4_000_000;

/** Cuts a text into words, runs of spaces and single signs, so that `**` and `(decidido)` show as what they are. */
export function tokens(text: string): string[] {
  return text.match(/[\p{L}\p{N}\p{M}]+|\s+|[^\p{L}\p{N}\p{M}\s]/gu) ?? [];
}

/** What changes between the old and the new raw text of a paragraph, word by word and sign by sign. */
export function paragraphChange(before: string, after: string): ParagraphChange {
  const old = tokens(before);
  const now = tokens(after);
  if (old.length * now.length > MOST_PAIRS) return byEnds(old, now);
  const shared = common(old, now);
  return { before: pieces(old, shared.old, 'removed'), after: pieces(now, shared.now, 'added') };
}

/** Which tokens of each side belong to their longest common sequence. */
function common(old: readonly string[], now: readonly string[]): { old: boolean[]; now: boolean[] } {
  const width = now.length + 1;
  const lengths = new Uint32Array((old.length + 1) * width);
  for (let i = old.length - 1; i >= 0; i--) {
    for (let j = now.length - 1; j >= 0; j--) {
      lengths[i * width + j] = old[i] === now[j]
        ? lengths[(i + 1) * width + j + 1] + 1
        : Math.max(lengths[(i + 1) * width + j], lengths[i * width + j + 1]);
    }
  }
  const inOld = old.map(() => false);
  const inNow = now.map(() => false);
  let i = 0;
  let j = 0;
  while (i < old.length && j < now.length) {
    if (old[i] === now[j]) {
      inOld[i++] = true;
      inNow[j++] = true;
    } else if (lengths[(i + 1) * width + j] >= lengths[i * width + j + 1]) {
      i++;
    } else {
      j++;
    }
  }
  return { old: inOld, now: inNow };
}

/** The tokens joined into pieces: shared ones as `same`, the others as `changed`, neighbours of a kind together. */
function pieces(list: readonly string[], shared: readonly boolean[], changed: 'removed' | 'added'): ChangePiece[] {
  const out: { text: string; kind: ChangePiece['kind'] }[] = [];
  list.forEach((token, at) => {
    const kind = shared[at] ? 'same' : changed;
    const last = out.at(-1);
    if (last?.kind === kind) last.text += token;
    else out.push({ text: token, kind });
  });
  return out;
}

/** For very long texts: what both share at the start and at the end, and the middle of each as changed. */
function byEnds(old: readonly string[], now: readonly string[]): ParagraphChange {
  let start = 0;
  while (start < old.length && start < now.length && old[start] === now[start]) start++;
  let end = 0;
  while (end < old.length - start && end < now.length - start && old[old.length - 1 - end] === now[now.length - 1 - end]) end++;
  const side = (list: readonly string[]) => list.map((_, at) => at < start || at >= list.length - end);
  return { before: pieces(old, side(old), 'removed'), after: pieces(now, side(now), 'added') };
}
