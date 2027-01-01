// Hermes has no `Intl.Segmenter`, and the desktop's rules (`ui/src/rules/documents/preparation.ts`) cut sentences with it. This gives them the one
// granularity they ask for, sentences, where the engine lacks it; a real `Intl.Segmenter` is left alone.
interface Piece {
  readonly segment: string;
  readonly index: number;
  readonly input: string;
}

class SentenceSegmenter {
  segment(input: string): Piece[] {
    const pieces: Piece[] = [];
    // A sentence ends at «.», «!», «?» or «…» (and any closing quote or bracket), followed by a space or the end of the text.
    const end = /[^.!?…]*(?:[.!?…]+["'»”)\]]*)(?:\s+|$)|[^.!?…]+$/gu;
    for (const match of input.matchAll(end)) {
      if (match[0].length > 0) pieces.push({ segment: match[0], index: match.index ?? 0, input });
    }
    return pieces;
  }
}

const intl = Intl as unknown as { Segmenter?: unknown };
if (typeof intl.Segmenter !== 'function') intl.Segmenter = SentenceSegmenter;
