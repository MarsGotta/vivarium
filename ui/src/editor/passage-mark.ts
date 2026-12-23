import { Extension } from '@tiptap/core';
import { heldMark, heldMarkKey } from './held-mark';

export const PASSAGE_MARK = heldMarkKey('vivarium-passage-mark');

/** The words an answer has taken her to, marked until she writes or moves the caret. */
export const PassageMark = Extension.create({
  name: 'passageMark',
  addProseMirrorPlugins: () => [heldMark(PASSAGE_MARK, true)],
});
