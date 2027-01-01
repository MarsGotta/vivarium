// LibreCrono's axis, shared by the Mac and the phone: the scale the dates ask for and where each falls. Plain TypeScript with
// no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { axisOf, barsOn, scalesOf } = await import('../../../ui/src/rules/story/season-axis.ts');
const { momentWords } = await import('../../../ui/src/rules/story/seasons.ts');

const day = (year, month = null, date = null) => ({ year, month, day: date });
const dated = (from, to = from, epoch = false) => ({ property: 'Cuándo', colour: 0, from: null, to: null, written: '', soft: false, dated: { from, to, epoch, era: 'a. C.' } });
const yearly = (from, to = from) => ({ property: 'Siembra', colour: 1, from, to, written: '', soft: false, dated: null });
const rows = (...seasons) => seasons.map((season, at) => ({ id: String(at), name: String(at), kind: 'k', seasons: [season] }));
const TODAY = day(2026, 11, 15);
const opens = (...seasons) => scalesOf(rows(...seasons)).opens;

test('E162 · the scale is the one the dates ask for: days, months, years or centuries', () => {
  assert.equal(opens(dated(day(2026, 11, 3)), dated(day(2026, 11, 20))), 'days');
  assert.equal(opens(dated(day(2026, 2, 3)), dated(day(2026, 11))), 'months');
  assert.equal(opens(dated(day(1789)), dated(day(1920))), 'years');
  assert.equal(opens(dated(day(1501), day(1600), true), dated(day(1920))), 'centuries');
});

// The same cases are read by the tests of `crates/engine/src/story/index/maps/timeline_dates.rs`: a story's axis and this one ask alike.
const SHARED = JSON.parse(readFileSync(new URL('../../../crates/engine/src/story/index/maps/timeline_scales.json', import.meta.url), 'utf8'));

test('E162 · the scale asked for is the one the engine asks for a story', () => {
  assert.ok(SHARED.length > 0);
  for (const { scale, dates } of SHARED) {
    assert.equal(opens(...dates.map((date) => dated(date.from, date.to, date.epoch))), scale, JSON.stringify(dates));
  }
});

test('E162 · dates with no year open the months, unless most name one', () => {
  assert.deepEqual(scalesOf(rows(yearly(3))).possible, ['anyYear']);
  assert.equal(opens(yearly(3), dated(day(1920))), 'anyYear');
  assert.equal(opens(yearly(3), dated(day(1789)), dated(day(1920))), 'years');
  assert.deepEqual(scalesOf(rows(yearly(3), dated(day(1789)), dated(day(1920)))).possible, ['anyYear', 'years', 'centuries']);
});

test('E162 · years and centuries have round marks, and each date falls in its place', () => {
  const found = rows(dated(day(1789)), dated(day(1920)));
  const years = axisOf(found, 'years', TODAY, 10);
  assert.deepEqual([years.ticks[0].label, years.ticks.at(-1).label, years.ticks.length <= 10], ['1780', '1920', true]);
  const [bar] = barsOn(years, found[1].seasons);
  assert.ok(bar.left > 0.85 && bar.left + bar.width <= 1);
  const centuries = axisOf(found, 'centuries', TODAY, 10);
  assert.deepEqual(centuries.ticks.slice(0, 2).map((tick) => tick.label), ['siglo XVIII', 'siglo XIX']);
  assert.equal(axisOf(rows(dated(day(-400)), dated(day(100))), 'centuries', TODAY, 10).ticks[0].label, 'siglo IV a. C.');
  assert.deepEqual(barsOn(years, [yearly(3)]), []);
});

test('E162 · a date written in figures is said in words', () => {
  assert.equal(momentWords('2026-11-03'), '3 de noviembre de 2026');
  assert.equal(momentWords('de 2026-11 a 2027-01'), 'de noviembre de 2026 a enero de 2027');
  assert.equal(momentWords('1920-1925'), '1920-1925');
});

test('E162 · colours go by order among the properties that draw in the scale shown', () => {
  const since = { ...dated(day(1789)), colour: 1 };
  const reaped = { ...yearly(7), colour: 2 };
  const found = rows({ ...yearly(3), colour: 0 }, since, reaped);
  const inks = (scale) => {
    const axis = axisOf(found, scale, TODAY, 10);
    return found.flatMap((row) => barsOn(axis, row.seasons).map((bar) => [bar.season.colour, bar.ink]));
  };
  assert.deepEqual(inks('anyYear'), [[0, 0], [2, 1]]);
  assert.deepEqual(inks('years'), [[1, 0]]);
});

test('E162 · a span over the new year is drawn on both sides, and spans that share a month take a line each', () => {
  const found = rows(yearly(11, 2), yearly(1, 3), yearly(5, 6));
  const bars = barsOn(axisOf(found, 'anyYear', TODAY, 10), found.map((row) => row.seasons[0]));
  assert.deepEqual(bars.map((bar) => [Math.round(bar.left * 12) + 1, Math.round(bar.width * 12), bar.lane]),
    [[1, 2, 1], [11, 2, 1], [1, 3, 2], [5, 2, 1]]);
});
