// The rules of the mark «Copa» (LogoCopaTamanos, LogoCopaEstados), read from the product's own module.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { copaForTone, copaPieces, copaTrunk, isFullMark, pieceDelay } = await import('../../../ui/src/rules/copa.ts');

test('copa · from 32 px up the mark is nine pieces with one light word; below it, three lines', () => {
  assert.equal(isFullMark(32), true);
  assert.equal(isFullMark(31), false);
  for (const [size, words] of [[88, 8], [32, 8], [18, 3], [15, 3]]) {
    const pieces = copaPieces(size, 'rest');
    assert.equal(pieces.length, words, `${size} px`);
    assert.equal(pieces.filter((piece) => piece.light).length, 1, `${size} px`);
  }
  assert.equal(copaTrunk(88).height, 42);
  assert.equal(copaTrunk(15).height, 48);
});

test('copa · without AI the small light line is a thinner one, and the full mark keeps its pieces', () => {
  const light = (size) => copaPieces(size, 'off').find((piece) => piece.light);
  assert.deepEqual([light(15).x, light(15).height], [9, 10]);
  assert.deepEqual([light(88).x, light(88).height], [10, 9.5]);
});

test('copa · «Abriendo» writes a word at a time within a second, and only it and the full working mark set delays', () => {
  const delays = copaPieces(88, 'opening').map((_, index) => pieceDelay(88, 'opening', index));
  assert.deepEqual(delays, [0, 100, 200, 300, 400, 500, 600, 700]);
  assert.equal(pieceDelay(88, 'working', 0), -1800);
  assert.equal(pieceDelay(88, 'working', 7), -225);
  assert.equal(pieceDelay(15, 'working', 1), null);
  assert.equal(pieceDelay(88, 'rest', 1), null);
});

test('copa · a status line moves the mark while it works and asks for attention only when something needs putting right', () => {
  assert.deepEqual(['info', 'success', 'warning', 'neutral'].map(copaForTone), ['working', 'rest', 'attention', 'rest']);
});
