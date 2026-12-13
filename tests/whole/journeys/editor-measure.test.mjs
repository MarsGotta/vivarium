// One measure for the text column in every state (polish after the author's test): the one the medium width gives,
// 70% of the room the editor has between 720 and 880 points, with even margins, whatever the side panel shows (the Chat
// tab used to cut it to 560), and the header of the part stays on one line while it fits.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { fakeClaude } from '../support/claude-review.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { mentionSpace, openMentionApp } from '../support/mentions.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

/** The medium measure: seven tenths of the room, between 720 and 880 points, and never more than the room. */
const measureFor = (room) => Math.min(room, Math.max(720, Math.min(880, room * 0.7)));
const TABS = ['Chat', 'Comentarios', 'Preparar'];

/** What the pane gives the text and what the text takes of it, with the header's lines. */
const measure = (browser) => browser.execute(() => {
  const pane = document.querySelector('main.pane');
  const column = document.querySelector('main.pane .column');
  const heading = document.querySelector('main.pane .heading');
  if (!pane || !column || !heading || !heading.getClientRects().length) return null;
  const style = getComputedStyle(pane);
  const box = column.getBoundingClientRect();
  const paneBox = pane.getBoundingClientRect();
  const room = pane.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
  const tops = new Set([...heading.children].filter((child) => child.getClientRects().length).map((child) => Math.round(child.getBoundingClientRect().top / 8)));
  return { chat: Boolean(document.querySelector('aside.panel.chat-open')), room, column: box.width, left: box.left - paneBox.left, right: paneBox.right - box.right, lines: tops.size, headingHeight: heading.getBoundingClientRect().height };
});

const chooseTab = async (browser, tab) => {
  await page(browser, 'click', tab, 'panel');
  await eventually(() => browser.execute((tab) => [...document.querySelectorAll('aside[aria-label="Panel"] ki-tab')].some((item) => item.textContent.trim() === tab && item.hasAttribute('selected')), tab), Boolean, { message: `the ${tab} tab`, timeout: 4000 }).catch(() => undefined);
  await new Promise((resolve) => setTimeout(resolve, 350));
};

test('polish-2 · the text column is the same width whatever the side panel shows, grows with the window, and keeps the header on one line', async () => {
  const space = mentionSpace();
  // Claude Code connected: the Chat tab is the one the author saw with its text column cut to 560.
  const fake = fakeClaude();
  const app = await openMentionApp(space, { env: fake.env });
  try {
    const { browser } = app;
    const seen = {};
    for (const width of [1300, 1640, 1700]) {
      await sizeViewport(browser, width, 900);
      for (const tab of TABS) {
        await chooseTab(browser, tab);
        const shown = await eventually(() => measure(browser), (found) => found && found.column > 0 && found.chat === (tab === 'Chat'), { message: `the column at ${width} with ${tab}` });
        const where = `at ${width} with ${tab}: ${JSON.stringify(shown)}`;
        assert.ok(Math.abs(shown.column - measureFor(shown.room)) <= 1, `the column follows its room with no rule of its own for the tab ${where}`);
        assert.ok(Math.abs(shown.left - shown.right) <= 1, `the side margins are even ${where}`);
        assert.equal(shown.chat, tab === 'Chat', `the panel shows the chat only on its tab ${where}`);
        seen[`${width}/${tab}`] = shown;
      }
    }
    // The panel of the Chat tab is drawn wider (EstadosChat), so it leaves the text less room: the rule above is the same for
    // it, and it is the only reason its column may differ from the other tabs' at one window size.
    for (const tab of TABS) {
      assert.equal(seen[`1640/${tab}`].column, 720, `at 1640 every tab gives the same column, the Chat tab too: ${JSON.stringify(seen[`1640/${tab}`])}`);
    }
    for (const width of [1300, 1640, 1700]) {
      assert.equal(seen[`${width}/Comentarios`].column, seen[`${width}/Preparar`].column, `at ${width} the tabs give one column`);
    }
    for (const tab of TABS) {
      assert.ok(seen[`1700/${tab}`].lines === 1 && seen[`1700/${tab}`].headingHeight <= 48, `the header stays on one line at 1700 with ${tab}: ${JSON.stringify(seen[`1700/${tab}`])}`);
    }
    assert.ok(seen['1700/Chat'].column > seen['1300/Chat'].column + 40, `the column grew with the window: ${seen['1300/Chat'].column} then ${seen['1700/Chat'].column}`);
    await page(browser, 'click', 'Mostrar u ocultar el panel', 'titleBar');
    const closed = await eventually(() => measure(browser), (found) => found && found.room > seen['1700/Preparar'].room, { message: 'the column with the side panel closed' });
    assert.ok(Math.abs(closed.column - measureFor(closed.room)) <= 1, `with the panel closed the column follows the same rule: ${JSON.stringify(closed)}`);
    assert.ok(Math.abs(closed.left - closed.right) <= 1, 'and its margins stay even');
    await page(browser, 'click', 'Mostrar u ocultar el panel', 'titleBar');

    await page(browser, 'click', 'Modo foco');
    const focused = await eventually(() => browser.execute(() => {
      const column = document.querySelector('.focus-mode .column');
      return column ? { column: column.getBoundingClientRect().width, left: column.getBoundingClientRect().left, right: innerWidth - column.getBoundingClientRect().right } : null;
    }), Boolean, { message: 'the column in focus mode' });
    assert.ok(focused.column >= 720 && focused.column <= 880, `in focus mode the column has the same measure: ${JSON.stringify(focused)}`);
    assert.ok(Math.abs(focused.left - focused.right) <= 1, 'and even margins');
  } finally {
    await app.close();
    fake.close();
    removeSpace(space);
  }
});
