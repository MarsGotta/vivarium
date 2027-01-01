// What both apps say before a part is marked as published (E64, Publicar.dc.html); no window.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { factsLine, openLine, readingLine, sinceLine } = await import('../../../ui/src/rules/publishing/publish.ts');
const { publishWords } = await import('../../../ui/src/rules/phrases.ts');
const { openByGroup } = await import('../../../ui/src/rules/review/review.ts');
const { markRefused } = await import('../../../ui/src/rules/publishing/book.ts');

test('E64 · what is still open is said by its kind, and nothing when nothing is', () => {
  const comments = [{ label: 'Historia', own: false, count: 1 }];
  assert.equal(openLine({ misspelled: 1, slips: 0 }, comments), 'Queda abierto: 1 falta y 1 comentario de historia');
  assert.equal(openLine({ misspelled: 0, slips: 0 }, []), null);
});

test('E64 · the open comments are counted by the reading each came from, hers apart', () => {
  const readings = [{ id: 'story', label: 'Historia', labels: ['continuidad'], chosen: true }];
  const comment = (author, label, status = 'open') => ({ author, label, status });
  const counted = openByGroup([comment('ai', 'continuidad'), comment('ai', 'continuidad', 'resolved'), comment('author', null)], readings);
  assert.deepEqual(counted.map(({ own, count }) => [own, count]), [[false, 1], [true, 1]]);
});

test('the facts that turn firm are named up to three, and the rest are counted', () => {
  assert.equal(factsLine([]), null);
  assert.match(factsLine(['uno', 'dos', 'tres', 'cuatro', 'cinco']), /uno; dos; tres; .*2/);
});

test('the reading time, the changes since the last reading and the title of the question', () => {
  assert.equal(readingLine(6), 'Unos 6 minutos de lectura');
  assert.equal(sinceLine(null), 'No impide publicar.');
  assert.equal(sinceLine({ at: '2026-12-24T14:41:00+00:00', readings: [], changed: 2 }), 'Has cambiado 2 párrafos desde la última lectura. No impide publicar.');
  assert.equal(publishWords({ label: 'Parte (III)', level: { gender: 'feminine' } }, '¿Marcar {article} {label} como {published}?'), '¿Marcar la parte (III) como publicada?');
});

test('E156 · a mark of publication that is refused says why, in the words one text is refused with', () => {
  assert.equal(markRefused('externalEditConflict', false), 'La obra ha cambiado fuera de Vivarium. No se ha marcado como publicada.');
  assert.equal(markRefused('saveFailed', false), 'No se ha podido guardar la obra. No se ha marcado como publicada.');
  assert.equal(markRefused('io', false), 'No se ha podido leer la obra. No se ha marcado como publicada.');
  assert.equal(markRefused(null, false), 'No se ha podido leer la obra. No se ha marcado como publicada.');
  assert.equal(markRefused('io', true), 'No se ha podido leer la última publicación. No se ha marcado como publicada.');
});
