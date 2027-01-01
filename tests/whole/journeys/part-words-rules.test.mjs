// The words of the level a work publishes, which Métricas and Entregas say on both apps; no window.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { partWords } = await import('../../../ui/src/rules/story/metrics-board.ts');

const level = (noun, numbering) => ({ noun, plural: `${noun}s`, gender: 'masculine', publishable: true, numbering });

test('the level that numbers gives its words, or else the first that is published, or else the plain ones', () => {
  assert.equal(partWords([level('prólogo', 'none'), level('poema', 'perParent')]).noun, 'poema');
  assert.equal(partWords([level('prólogo', 'none')]).noun, 'prólogo');
  assert.deepEqual(partWords([]), { noun: 'rama', plural: 'partes', gender: 'feminine' });
});
