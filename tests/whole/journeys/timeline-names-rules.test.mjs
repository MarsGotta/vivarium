// How the Cronología names a part in a few letters, read from the product's own module; the phone shares it.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { partShort } = await import('../../../ui/src/rules/story/timeline-days.ts');

const short = (label, groupLabel = null) => partShort({ label, groupLabel });

test('timeline · a part of a chapter with no title is named by the chapter\'s number, never by the word «Parte»', () => {
  assert.equal(short('Parte (II)', '8 · La feria'), '8 (II)');
  assert.equal(short('Parte (II)', 'Capítulo 4'), '4 (II)');
  assert.equal(short('Parte (I)', 'Tema 3.2'), '3.2 (I)');
});

test('timeline · a part of a chapter with no number keeps the chapter\'s name, and one that hangs from none its own', () => {
  assert.equal(short('Parte (II)', 'Prólogo'), 'Prólogo (II)');
  assert.equal(short('Parte (II)'), 'Parte (II)');
});

test('timeline · a chapter\'s own words keep their number, an eve or a plan its first word', () => {
  assert.equal(short('Capítulo 5', 'Episodio 1'), 'Capítulo 5');
  assert.equal(short('Capítulo 4 · La marea'), 'Capítulo 4');
  assert.equal(short('8 · La feria', 'Episodio 1'), '8');
  assert.equal(short('Víspera · La carta', 'Episodio 1'), 'Víspera');
  assert.equal(short('Víspera del faro'), 'Víspera');
});
