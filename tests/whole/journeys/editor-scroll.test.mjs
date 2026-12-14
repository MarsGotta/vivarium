// gdd:order-9 order-10 — The editor stops where the text ends and shows a calm scrollbar.
import assert from 'node:assert/strict';
import { appendFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { sizeViewport } from '../support/design-page.mjs';
import { mentionSpace, openMentionApp } from '../support/mentions.mjs';
import { PART_2 } from '../support/paths.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

test('order-9 · the editor cannot scroll past the end: the last block stays in view at maximum scroll', async () => {
  const space = mentionSpace();
  // A part long enough to scroll in an ordinary window.
  appendFileSync(path.join(space, PART_2), Array.from({ length: 60 }, (_, index) => `\nPárrafo número ${index + 1}: la marea subía despacio y nadie contestó en el muelle.\n`).join(''));
  const app = await openMentionApp(space);
  try {
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    const shown = await eventually(() => browser.execute(() => {
      const pane = document.querySelector('main.pane');
      const blocks = [...pane.querySelectorAll('.ProseMirror > *')];
      if (!blocks.length || pane.scrollHeight <= pane.clientHeight) return null;
      pane.scrollTop = pane.scrollHeight;
      const view = pane.getBoundingClientRect();
      const last = blocks.at(-1).getBoundingClientRect();
      const style = getComputedStyle(pane);
      return {
        lastTop: last.top - view.top, lastBottom: last.bottom - view.top, view: view.height,
        below: view.bottom - last.bottom, content: pane.scrollHeight,
        past: [...pane.querySelectorAll('*')].filter((node) => node.getBoundingClientRect().bottom > last.bottom + 8 && node.getBoundingClientRect().height > 0)
          .map((node) => `${node.localName}.${node.className} ${Math.round(node.getBoundingClientRect().bottom - last.bottom)}`).slice(0, 8), scrollbar: style.scrollbarWidth, overflow: style.overflowY,
      };
    }), Boolean, { message: 'the editor scrolled to its end' });
    assert.ok(shown.lastBottom > 0 && shown.lastTop < shown.view, `the last block is in view: ${JSON.stringify(shown)}`);
    assert.ok(shown.below <= shown.view / 3 + 1, `at most a third of the window below the text: ${JSON.stringify(shown)}`);
    assert.equal(shown.overflow, 'auto');
    assert.notEqual(shown.scrollbar, 'none', 'the scrollbar is shown');
  } finally {
    await app.close();
    removeSpace(space);
  }
});

// order-10 (assumed): the text column follows the editor pane, between 720 and 880 points, and the header and the Preparar
// bar share its width.
test('order-10 · the text column grows with the editor pane, and the header and the Preparar bar line up with it', async () => {
  const space = mentionSpace();
  const app = await openMentionApp(space);
  try {
    const { browser } = app;
    const measure = () => browser.execute(() => {
      const box = (query) => document.querySelector(query)?.getBoundingClientRect();
      const pane = document.querySelector('main.pane');
      const style = getComputedStyle(pane);
      const column = box('main.pane .column');
      return {
        room: pane.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight),
        column: column.width, left: column.left,
        heading: box('main.pane .heading')?.left, bar: box('main.pane .prepare-bar')?.left, barWidth: box('main.pane .prepare-bar')?.width,
      };
    });
    const expected = (room) => Math.min(640, room);
    const seen = [];
    for (const width of [1100, 1700]) {
      await sizeViewport(app.browser, width, 800);
      const shown = await eventually(measure, (value) => value.barWidth > 0, { message: `the column at ${width}` });
      assert.ok(Math.abs(shown.column - expected(shown.room)) <= 2, `column ${shown.column} for a pane of ${shown.room} at ${width}`);
      assert.ok(Math.abs(shown.heading - shown.left) <= 1 && Math.abs(shown.bar - shown.left) <= 1, `the header and the bar start with the text: ${JSON.stringify(shown)}`);
      assert.ok(Math.abs(shown.barWidth - shown.column) <= 2, `the bar is as wide as the text: ${JSON.stringify(shown)}`);
      seen.push(shown.column);
    }
    assert.ok(seen[1] >= seen[0] && seen[1] === 640, `the column is the drawn measure once the window has room for it: ${seen}`);
  } finally {
    await app.close();
    removeSpace(space);
  }
});
