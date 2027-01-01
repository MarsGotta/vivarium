// What the page of a root says about where it appears. Plain TypeScript with no framework, so it is run as it is.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import '../support/ts-source.mjs';

const { chapterStrip, sceneTally } = await import('../../../ui/src/rules/roots/connections.ts');

const node = (id, parentId, container, firm = false) => ({ id, parentId, container, firm, label: id, level: { id: 'x', noun: 'capítulo', plural: 'capítulos', holdsPlan: false } });
const NODES = [
  node('episode', null, true),
  node('ch-1', 'episode', true), node('ch-1/a', 'ch-1', false, true),
  node('ch-2', 'episode', true), node('ch-2/a', 'ch-2', false),
];
const PLAN = { one: 'plan', many: 'planes' };

test('roots · a chapter whose own text names a root lights its cell, as the count under the strip says (v1-spec, the strip by chapter)', () => {
  const states = (ids) => chapterStrip(NODES, new Set(ids)).map((cell) => cell.state);
  assert.deepEqual(states(['ch-1/a', 'ch-2']), ['published', 'draft']);
  assert.deepEqual(states(['ch-1']), ['draft', 'none']);
});

test('roots · a scene in a chapter\'s own words is counted in that chapter, like the dot that stands for it', () => {
  const tally = sceneTally(NODES, [{ branchId: 'ch-1/a', count: 1 }, { branchId: 'ch-2', count: 2 }], PLAN);
  assert.deepEqual([tally.inside, tally.chapters, tally.outside], [3, 2, []]);
});
