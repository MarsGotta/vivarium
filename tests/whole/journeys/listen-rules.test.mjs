// listen-edges (editor part): which sentence the reading is on after the text around it is edited.
// The rule is plain TypeScript with no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { isSameSentence, matchingSentence } = await import('../../../ui/src/rules/language/listen-sentences.ts');

const sentence = (blockId, from, to, text, fixed) => ({ blockId, from, to, text, ...(fixed ? { fixed } : {}) });

test('listen-edges · splitting a paragraph before the sentence being read leaves it the sentence being read', () => {
  // "Nora espera. Iris llega. La puerta cae." with the second sentence being read, then the paragraph split before it:
  // the sentence has moved two positions on and sits in a new block.
  const spoken = sentence('b1', 16, 28, 'Iris llega.');
  const after = [sentence('b1', 1, 13, 'Nora espera.'), sentence('b9', 16, 28, 'Iris llega.'), sentence('b9', 29, 44, 'La puerta cae.')];
  assert.equal(matchingSentence(after, spoken), 1, 'the reading goes on from the next sentence, not from this one again');
});

test('listen-edges · a changed text or a changed place is another sentence', () => {
  const spoken = sentence('b1', 16, 28, 'Iris llega.');
  assert.equal(isSameSentence(spoken, sentence('b1', 16, 29, 'Iris llega!')), false);
  assert.equal(isSameSentence(spoken, sentence('b1', 20, 32, 'Iris llega.')), false);
});

test('listen-edges · a block the editor cannot model is told by its block and its words', () => {
  const spoken = sentence('f1', 4, 40, 'Dijo algo. Y se fue.', { from: 0, to: 10 });
  assert.equal(isSameSentence(spoken, sentence('f1', 4, 40, 'Dijo algo. Y se fue.', { from: 0, to: 10 })), true);
  assert.equal(isSameSentence(spoken, sentence('f2', 4, 40, 'Dijo algo. Y se fue.', { from: 0, to: 10 })), false);
  assert.equal(isSameSentence(spoken, sentence('f1', 4, 40, 'Dijo algo. Y se fue.', { from: 11, to: 20 })), false);
});
