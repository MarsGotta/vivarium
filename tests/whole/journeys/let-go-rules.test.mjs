// Where the words of a paragraph Esc let go of go back: plain rules (ui/src/rules/writing/held-paragraph.ts).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { goingBack } = await import('../../../ui/src/rules/writing/held-paragraph.ts');

const paragraph = (id, text) => ({ kind: 'paragraph', id, runs: [{ text, bold: false, italic: false }] });

/** She opened b2 and typed; the document was read again since, and its blocks are named anew. */
const was = paragraph('b2', 'El farol es de Iris.');
const typed = paragraph('b2', 'El farol es de Iris. Y nada más.');
const more = paragraph('n1', 'Nora calla.');
const now = [paragraph('c1', 'Una nota.'), paragraph('c2', 'El farol es de Iris.'), paragraph('c3', 'Theo no lo sabe.')];

test('the words go back over the block that reads as the paragraph did, under the name it has now', () => {
  const back = goingBack(now, { was, after: null, words: [typed, more] });
  assert.deepEqual(back, { place: { replace: 'c2' }, words: [{ ...typed, id: 'c2' }, more] });
});

test('a paragraph that reads otherwise now, or as another one does, has no place to go back to', () => {
  const changed = [now[0], paragraph('c2', 'El farol es de Theo.'), now[2]];
  assert.equal(goingBack(changed, { was, after: null, words: [typed] }), null);
  assert.equal(goingBack([...now, paragraph('c4', 'El farol es de Iris.')], { was, after: null, words: [typed] }), null);
});

test('a new paragraph goes back after the block it was added to, or at the end when it was added there', () => {
  assert.deepEqual(goingBack(now, { was: null, after: was, words: [more] }), { place: { after: 'c2' }, words: [more] });
  assert.deepEqual(goingBack(now, { was: null, after: null, words: [more] }), { place: { after: null }, words: [more] });
  assert.equal(goingBack([now[0]], { was: null, after: was, words: [more] }), null);
});
