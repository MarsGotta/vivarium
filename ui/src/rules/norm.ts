// Plain TypeScript, no framework: the words of what Vivarium sees in a part by itself, without AI (Revisar, «Al momento»).
import { es, fill } from '../copy/es';
import type { NormKind, NormSlip } from '../engine/bindings';

/** A misspelling with the correction the checker would write, by the word it is about; the fix leaves out the ones with none. */
export interface Misspelling {
  readonly word: string;
  readonly correction: string | null;
}

/** One of the things «Uno a uno» goes through: a misspelling or a slip of the norm. */
export type Slip =
  | { readonly kind: 'spelling'; readonly word: string; readonly correction: string }
  | { readonly kind: 'norm'; readonly slip: NormSlip };

/** What names a slip of the norm from one check to the next, so that one the author left stays left while the text around it is the same. */
export function slipKey(slip: NormSlip, before: string): string {
  return `${slip.kind}:${before}`;
}

/** Where what somebody says with a dash ends: before the next dash, or with its sentence. */
const SAID = /\s[-–—]|[.!?…]+["»”']?(?=\s|$)|\n/;

/** What is marked in the text for a slip, in its block's offsets: a dash marks the words it opens, as a lone dash is hardly seen. */
export function markedRange(slip: Pick<NormSlip, 'kind' | 'markStart' | 'markEnd'>, text: string): [number, number] {
  if (slip.kind !== 'dash') return [slip.markStart, slip.markEnd];
  const end = SAID.exec(text.slice(slip.markEnd));
  if (!end) return [slip.markStart, text.length];
  const closing = /^\s/.test(end[0]) ? 0 : end[0].length;
  return [slip.markStart, slip.markEnd + end.index + closing];
}

/** «1 falta», «3 avisos», or «en orden» when there is nothing. */
export function countLine(count: number, words: { readonly one: string; readonly many: string }): string {
  if (count === 0) return es.norm.inOrder;
  return count === 1 ? words.one : fill(words.many, { n: String(count) });
}

/** The button that corrects everything at once: «Arreglar los 4», or «Arreglar» when there is only one. */
export function fixLabel(count: number): string {
  return count === 1 ? es.norm.fixOne : fill(es.norm.fix, { n: String(count) });
}

/** «Rayas y comillas · 2 de 3»: what the author is on, and where it stands among those of its row of the panel. */
export function stepTitle(slips: readonly Slip[], at: number): string {
  const current = slips[at];
  if (!current) return '';
  const row = slips.filter(({ kind }) => kind === current.kind);
  return fill(es.norm.step, {
    row: current.kind === 'spelling' ? es.norm.spelling : es.norm.marks,
    n: String(row.indexOf(current) + 1), total: String(row.length),
  });
}

/** How many words make a sentence hard to follow. */
export const LONG_SENTENCE = 40;

/** «1 frase de más de 40 palabras», or nothing when there is none. */
export function longLine(lengths: readonly number[]): string {
  const count = lengths.filter((length) => length > LONG_SENTENCE).length;
  if (!count) return '';
  return fill(count === 1 ? es.norm.longOne : es.norm.longLine, { count: String(count), words: String(LONG_SENTENCE) });
}

/** Why a slip is one, in a sentence: «El diálogo se abre con raya, no con guion.». */
export function whyLine(slip: Slip): string {
  if (slip.kind === 'spelling') return es.norm.why.spelling;
  return es.norm.why[slip.slip.kind satisfies NormKind];
}

/** How the sentences of a part go: all much alike, or varied. Lengths in words. */
export function rhythmLine(lengths: readonly number[]): string {
  if (lengths.length < 2) return es.norm.rhythmEven;
  const mean = lengths.reduce((total, length) => total + length, 0) / lengths.length;
  const spread = Math.sqrt(lengths.reduce((total, length) => total + (length - mean) ** 2, 0) / lengths.length);
  return spread >= mean / 3 ? es.norm.rhythmVaried : es.norm.rhythmEven;
}
