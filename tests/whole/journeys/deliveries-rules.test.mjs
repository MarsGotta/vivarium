// What Entregas says of the parts and their days. The Mac and the phone share these rules, plain TypeScript with no framework, so they
// are run as they are.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { daysWritten, orderWords } = await import('../../../ui/src/rules/publishing/deliveries.ts');

/** Tuesday 15 December 2026. */
const TODAY = '2026-12-15';
const part = (short, date) => ({ branchId: short, short, date, status: 'draft', written: true });

test('E73 · the question about the order names the days of the parts that would stay, and how many would move', () => {
  const said = orderWords({ part: part('9 (I)', '2026-12-18'), to: '2026-12-22', behind: [part('9 (II)', '2026-12-19'), part('10 (I)', '2026-12-20')] }, TODAY, 'feminine');
  assert.deepEqual(said, {
    title: '9 (I) pasa al martes 22', behind: 'Detrás van 9 (II) y 10 (I).', only: 'Mover solo esta', onlyBody: 'Las otras se quedan en el 19 y el 20',
    all: 'Mover las tres', allBody: 'Con los mismos días entre ellas',
  });
});

test('E73 · one part behind is told as one, two on a day give it once, and a day of another month says which', () => {
  const words = (behind, gender = 'feminine') => orderWords({ part: part('9 (I)', '2026-12-18'), to: '2027-01-08', behind }, TODAY, gender);
  assert.equal(words([part('9 (II)', '2026-12-19')]).onlyBody, 'La otra se queda en el 19');
  assert.equal(words([part('9 (II)', '2026-12-19')], 'masculine').onlyBody, 'El otro se queda en el 19');
  assert.equal(words([part('9 (II)', '2026-12-20'), part('10 (I)', '2026-12-20')], 'masculine').onlyBody, 'Los otros se quedan en el 20');
  assert.equal(words([part('10 (I)', '2027-01-05'), part('9 (II)', '2026-12-30')]).onlyBody, 'Las otras se quedan en el 30 y el 5 de enero');
  assert.equal(words([part('9 (II)', '2026-12-19')], 'masculine').all, 'Mover los dos');
});

test('E73 · a day that is to come is understood as «viernes», «mañana» or «22», and never one before today', () => {
  assert.deepEqual(daysWritten('vier', TODAY), ['2026-12-18', '2026-12-25']);
  assert.deepEqual(daysWritten('mañana', TODAY), ['2026-12-16']);
  assert.deepEqual(daysWritten('hoy', TODAY), [TODAY]);
  assert.deepEqual(daysWritten('22', TODAY), ['2026-12-22']);
  assert.deepEqual(daysWritten('3', TODAY), ['2027-01-03']);
  assert.deepEqual(daysWritten('ayer', TODAY), []);
});

test('E73 · the day a part came out is understood as «viernes», «ayer» or «22», and never one after today', () => {
  const gone = (words) => daysWritten(words, TODAY, -1);
  assert.deepEqual(gone('vier'), ['2026-12-11', '2026-12-04']);
  assert.deepEqual(gone('martes'), [TODAY, '2026-12-08']);
  assert.deepEqual(gone('ayer'), ['2026-12-14']);
  assert.deepEqual(gone('hoy'), [TODAY]);
  assert.deepEqual(gone('3'), ['2026-12-03']);
  assert.deepEqual(gone('22'), ['2026-11-22']);
  assert.deepEqual(gone('31'), ['2026-10-31']);
  assert.deepEqual(gone('mañana'), []);
});
