// What a `grafica` fence says, read by the screen. Plain TypeScript with no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { chartOf, numberOf, pointsOf } = await import('../../../ui/src/rules/documents/fence.ts');
const { drawnKind } = await import('../../../ui/src/rules/writing/rich.ts');

// The same cases are read by the tests of `crates/core/src/publishing/outputs/chart.rs`: the page and the files draw alike.
const SHARED = JSON.parse(readFileSync(new URL('../../../crates/core/src/publishing/outputs/chart_cases.json', import.meta.url), 'utf8'));

test('charts and figure · a chart on the screen is read as the engine reads it for the files', () => {
  assert.ok(SHARED.charts.length > 0);
  for (const { say, fence, rows, unread } of SHARED.charts) {
    const chart = chartOf(fence);
    assert.deepEqual(pointsOf(chart), rows.map(([name, value]) => ({ name, value: numberOf(value) })), say);
    assert.equal(chart.unread, unread, say);
  }
});

test('charts and figure · the word of a fence says what is drawn, in any case', () => {
  for (const [info, kind] of Object.entries(SHARED.fences)) assert.equal(drawnKind(info) ?? '', kind, info);
});
