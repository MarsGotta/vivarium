// maps-11: what the map shows when a node she put down, or a «Reordenar», could not be written. Plain TypeScript, run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { broughtBack, putBack } = await import('../../../ui/src/rules/story/map-pins.ts');

const THEO = 'roots/characters/theo.md';
const IRIS = 'roots/characters/iris.md';
const shown = (pins) => Object.fromEntries(pins);

test('a move that could not be kept puts back that node alone, and a node moved meanwhile stays', () => {
  const before = new Map([[THEO, { x: 1, y: 1 }]]);
  const theo = { x: 10, y: 20 };
  const now = new Map(before).set(THEO, theo).set(IRIS, { x: 30, y: 40 });
  assert.deepEqual(shown(putBack(now, before, THEO, theo)), { [THEO]: { x: 1, y: 1 }, [IRIS]: { x: 30, y: 40 } });
});

test('a node with no pin before goes back to where the links put it', () => {
  const theo = { x: 10, y: 20 };
  assert.deepEqual(shown(putBack(new Map([[THEO, theo]]), new Map(), THEO, theo)), {});
});

test('a node moved again since, or let go by «Reordenar», is not touched by the earlier failure', () => {
  const first = { x: 10, y: 20 };
  assert.deepEqual(shown(putBack(new Map([[THEO, { x: 50, y: 60 }]]), new Map(), THEO, first)), { [THEO]: { x: 50, y: 60 } });
  assert.deepEqual(shown(putBack(new Map(), new Map([[THEO, { x: 1, y: 1 }]]), THEO, first)), {});
});

test('a «Reordenar» that could not be kept brings the pins back, and keeps the node put down since', () => {
  const before = new Map([[THEO, { x: 1, y: 1 }], [IRIS, { x: 2, y: 2 }]]);
  const now = new Map([[IRIS, { x: 30, y: 40 }]]);
  assert.deepEqual(shown(broughtBack(now, before)), { [THEO]: { x: 1, y: 1 }, [IRIS]: { x: 30, y: 40 } });
});
