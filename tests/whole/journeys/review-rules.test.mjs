// The rules of the comments and of the close's proposals that need no window (ui/src/rules/review).
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { aroundCut, noneLeftOpen } = await import('../../../ui/src/rules/review/review.ts');
const { herWords } = await import('../../../ui/src/rules/review/close-proposal.ts');

/** As much of each side as a comment keeps: the 32 characters next to its fragment, wherever they begin and end. */
const kept = (before, after) => ({ prefix: before.slice(-32), suffix: after.slice(0, 32) });

test('P8 · a cut keeps the whole words at each side of what was kept', () => {
  assert.deepEqual(aroundCut(kept('Iris caminaba delante, con las manos hundidas en el chaquetón', ' y Nora contaba las barcas amarradas como quien cuenta.')),
    { before: 'manos hundidas en el chaquetón', after: ' y Nora contaba las barcas' });
});

test('P8 · a side shorter than what a comment keeps is whole: the text starts or ends there', () => {
  assert.deepEqual(aroundCut({ prefix: 'Nora esperó', suffix: ' y se fue.' }), { before: 'Nora esperó', after: ' y se fue.' });
  assert.deepEqual(aroundCut({ prefix: '', suffix: '' }), { before: '', after: '' });
});

test('P8 · the words around a cut stay in its paragraph, and a line broken by hand is one', () => {
  assert.deepEqual(aroundCut(kept('Antes de la campana.\r\n\r\nIris miró\nel abrigo', ' de Theo\ny calló.\n\nDespués nadie dijo nada más en el muelle.')),
    { before: 'Iris miró el abrigo', after: ' de Theo y calló.' });
});

const card = (status, author = 'ai', ranges = 1) => ({ comment: { status, author }, ranges: Array.from({ length: ranges }) });

test('P8 · «no open comments» is said only when the panel has none to show under any label', () => {
  assert.equal(noneLeftOpen([card('accepted'), card('rejected')]), true);
  // A norm warning of Vivarium's own with no fragment left is in no list of the panel.
  assert.equal(noneLeftOpen([card('accepted'), card('open', 'vivarium', 0)]), true);
  assert.equal(noneLeftOpen([card('accepted'), card('open')]), false, 'one that a filter may hide is still open');
  assert.equal(noneLeftOpen([card('open', 'ai', 0)]), false, 'a loose one waits under its own line');
  assert.equal(noneLeftOpen([]), false, 'a part with no comment has its own words');
});

test('close-6 · words that differ from the proposed ones only in their line breaks are not hers', () => {
  const proposed = 'Nora no suelta las cartas;\r\nIris ha visto el cordel.';
  assert.equal(herWords('Nora no suelta las cartas;\nIris ha visto el cordel.', proposed), null);
  assert.equal(herWords(proposed, proposed), null);
  const changed = 'Nora no suelta las cartas; Iris ha visto el cordel.';
  assert.equal(herWords(changed, proposed), changed);
});
