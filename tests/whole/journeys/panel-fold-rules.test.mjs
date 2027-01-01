// The panel folds by itself in a window under 1200 points and in a document, and comes back when that is over, unless the
// author has said since what she wants (owner decision, the panel; PropDocumento). Plain TypeScript, run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { UNFOLDED, folding, setByHand } = await import('../../../ui/src/rules/shell/panel-fold.ts');

const after = (...steps) => steps.reduce((fold, step) => step(fold), UNFOLDED);
const enter = (reason) => (fold) => folding(fold, reason, true);
const leave = (reason) => (fold) => folding(fold, reason, false);
const show = () => setByHand(true);
const hide = () => setByHand(false);

test('panel · a document and a narrow window fold it, and it comes back when they are over', () => {
  assert.equal(after(enter('document')).shown, false);
  assert.equal(after(enter('document'), leave('document')).shown, true);
  assert.equal(after(enter('window'), leave('window')).shown, true);
});

test('panel · what she folded herself stays folded', () => {
  assert.equal(after(hide, enter('document'), leave('document')).shown, false);
  assert.equal(after(enter('document'), show, hide, leave('document')).shown, false);
  assert.equal(after(enter('window'), show, hide, leave('window')).shown, false);
});

test('panel · leaving a document in a narrow window leaves it folded until the window grows', () => {
  const left = after(enter('document'), enter('window'), leave('document'));
  assert.equal(left.shown, false);
  assert.equal(folding(left, 'window', false).shown, true);
});

test('panel · a window that grows over a document leaves it folded until the document is left', () => {
  const wide = after(enter('window'), enter('document'), leave('window'));
  assert.equal(wide.shown, false);
  assert.equal(folding(wide, 'document', false).shown, true);
});

test('panel · opened by hand in a document, it is what the narrow window folds and gives back', () => {
  assert.equal(after(enter('document'), show, enter('window'), leave('window')).shown, true);
});
