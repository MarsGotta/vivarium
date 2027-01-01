// The days of the interface: it counts them with a function of its own, held here to the cases the core is held to
// (`days_count_from_the_epoch` in crates/core/src/story/when_day.rs). Plain TypeScript, run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { dayNumber, isIsoDate } = await import('../../../ui/src/rules/dates.ts');
const { rowDayWords } = await import('../../../ui/src/rules/phrases.ts');

test('a day is counted from 1970 as the engine counts it', () => {
  const cases = [['1600-01-01', -135_140], ['1969-12-31', -1], ['1970-01-01', 0], ['1998-11-28', 10_558], ['2000-02-29', 11_016],
    ['2000-03-01', 11_017], ['2026-12-31', 20_818], ['2100-03-01', 47_541]];
  assert.deepEqual(cases.map(([day]) => [day, dayNumber(day)]), cases);
  assert.ok(cases.every(([day]) => isIsoDate(day)));
  assert.equal(isIsoDate('2026-02-30'), false);
});

test('at the end of a row, a day further back than six is its date said short, with the year when it is not this one', () => {
  const at = (year, month, day) => new Date(year, month - 1, day, 12).getTime() / 1000;
  const now = at(2026, 12, 18);
  assert.deepEqual([at(2026, 12, 18), at(2026, 12, 17), at(2026, 12, 12), at(2026, 12, 9), at(2025, 12, 9)].map((then) => rowDayWords(then, now)),
    ['hoy', 'ayer', 'hace 6 días', '9 dic', '9 dic 2025']);
});
