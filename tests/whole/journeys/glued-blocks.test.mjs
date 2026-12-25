// gdd:glued-blocks — a block that no blank line separates from the next one is not locked: the paragraph above a task
// list, the text under a heading, a lone linked item are edited like any other, and only what no block can hold stays
// read-only and says why on hover. The file keeps every byte of what the author did not touch.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const GLUED = [['space-additions/part-2-glued-blocks.md', PART_2]];
const blocksOf = (browser) => browser.execute(() => [...document.querySelector('.vv-prose').children].map((el) => ({
  tag: el.localName, text: el.textContent, fixed: el.classList.contains('vv-fixed'), title: el.title, task: el.matches('[data-type="taskList"], .vv-work:has(> [data-type="taskList"])'),
})));

test('glued-1 · the paragraph above a task list, the text under a title, a quote and a lone linked item are not locked', async (t) => {
  const space = makeSpace({ additions: GLUED });
  t.after(() => removeSpace(space));
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  const blocks = await blocksOf(browser);
  const locked = blocks.filter((block) => block.fixed);
  assert.equal(locked.length, 1, 'only the comment is read-only');
  assert.match(locked[0].text, /^<!-- nota/);
  // Owner decision of 2026-12-20 (editor-blocks-10): a comment of the file is edited as raw text, and its hover says so.
  assert.match(locked[0].title, /Comentario del archivo/, 'it says on hover that the comment is edited as text');
  const label = blocks.find((block) => block.text.startsWith('Rehecho esa noche'));
  assert.equal(label.tag, 'p', 'the paragraph is a paragraph, not raw text');
  assert.ok(!label.fixed);
  assert.ok(blocks.some((block) => block.task), 'the task list under it is a task list');
  assert.ok(blocks.some((block) => block.tag === 'blockquote'), 'the glued quote is a quote');
  assert.ok(blocks.some((block) => block.tag === 'ul' && block.text.includes('Una pieza enlazada')), 'the lone linked item is a list');
});

test('glued-2 · typing in the paragraph above the task list changes only that paragraph, and the newline between them stays', async (t) => {
  const space = makeSpace({ additions: GLUED });
  t.after(() => removeSpace(space));
  const original = text(space, PART_2);
  const app = await launchApp(space);
  t.after(() => app.close());
  const { browser } = app;
  await openPart(browser);
  const at = (await blocksOf(browser)).findIndex((block) => block.text.startsWith('Rehecho esa noche'));
  await page(browser, 'caret', at, 'end');
  await sleep(100);
  for (const ch of ' Y más') {
    await page(browser, 'insert', ch);
    await sleep(40);
  }
  const now = await eventually(() => text(space, PART_2), (source) => source !== original, { timeout: 12_000, message: 'the part is saved' });
  await sleep(800);
  const saved = text(space, PART_2);
  const first = original.split('\n');
  const lines = saved.split('\n');
  const row = first.findIndex((line) => line.startsWith('**Rehecho esa noche:**'));
  assert.equal(lines.length, first.length, `no line came or went (${now.length} bytes)`);
  assert.deepEqual(lines.filter((_, line) => line !== row), first.filter((_, line) => line !== row), 'every other line keeps its bytes, the task list under the paragraph included');
  assert.ok(lines[row].includes('Y más') && lines[row].startsWith('**Rehecho esa noche:**') && lines[row].includes('[Escaleta](../biblia/escaleta.md)'), 'the paragraph keeps its label and its link');
});
