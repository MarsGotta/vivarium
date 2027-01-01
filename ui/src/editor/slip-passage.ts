// What correcting something changes, told in its own sentence: «Uno a uno» shows it before the author says so. Nothing is
// changed here. Plain TypeScript over ProseMirror; no Angular.
import type { Node as ProseNode } from '@tiptap/pm/model';
import type { NormSlip } from '../engine/bindings';
import { FIXED } from '../rules/writing/blocks';
import { type Change, type PassagePiece, passageAround } from '../rules/writing/passage';
import { wordsOf } from './block-text';
import { blocksById } from './norm-marks';
import type { SpellingTarget } from './spelling-marks';

/** The sentence of a slip of the norm, with what its fix takes out and puts in. */
export function normPassage(doc: ProseNode, slip: NormSlip): PassagePiece[] | null {
  const block = blocksById(doc).get(slip.blockId);
  if (!block) return null;
  const text = block.node.type.name === FIXED ? String(block.node.attrs['text'] ?? '') : wordsOf(block.node).text;
  const changes: Change[] = slip.pieces.map(({ start, end, replacement }) => ({ start, end, text: replacement }));
  return passageAround(text, changes);
}

/** The sentence of a marked word, with the correction in its place. */
export function spelledPassage(doc: ProseNode, target: SpellingTarget, correction: string): PassagePiece[] | null {
  if (target.to > doc.content.size || doc.textBetween(target.from, target.to) !== target.word) return null;
  const at = doc.resolve(target.from);
  const start = doc.textBetween(at.start(), target.from, '\n', '\n').length;
  const text = doc.textBetween(at.start(), at.end(), '\n', '\n');
  return passageAround(text, [{ start, end: start + target.word.length, text: correction }]);
}
