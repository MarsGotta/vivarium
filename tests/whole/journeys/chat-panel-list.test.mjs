// The list of conversations beside the chat of a wide panel (owner decision, 24 December 2026): it folds, it is remembered as she left
// it, and with nothing to list it takes no room.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { withConversations } from '../support/chat-window.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { eventually } from '../support/ui.mjs';

const panel = (browser) => browser.execute(() => {
  const chat = document.querySelector('vv-panel vv-chat');
  const seen = (selector) => { const item = chat?.querySelector(selector); return item?.checkVisibility() ? item : null; };
  return {
    width: chat?.offsetWidth ?? 0,
    list: seen('nav') ? [...chat.querySelectorAll('nav .row-title')].map((row) => row.textContent.trim()) : null,
    menu: seen('vv-conversation-pick .pick-title')?.textContent.trim() ?? null,
    unfold: seen('vv-chat-header .unfold') !== null,
    focus: document.activeElement?.className ?? '',
  };
});
const waitFor = (browser, held, message) => eventually(() => panel(browser), held, { message });
const click = (browser, selector) => browser.execute((selector) => document.querySelector(`vv-panel vv-chat ${selector}`).click(), selector);
const widen = async (browser) => {
  await sizeViewport(browser, 1440, 900);
  await browser.execute(() => {
    const handle = [...document.querySelectorAll('vv-column-handle')][1].querySelector('[role="separator"]');
    handle.focus();
    handle.dispatchEvent(new KeyboardEvent('keydown', { key: 'End', bubbles: true, cancelable: true }));
  });
  await waitFor(browser, ({ width }) => width > 600, 'a wide panel');
};

test('chat-list-1 · in a wide panel the list folds to the name of the conversation and comes back, and the space remembers it', () =>
  withConversations({}, async (browser, { space }) => {
    await widen(browser);
    const open = await waitFor(browser, ({ list }) => list?.length === 4, 'the list beside the chat');
    assert.equal(open.menu, null, 'the name is no menu while the list is there');
    await click(browser, 'nav .fold');
    const folded = await waitFor(browser, ({ list, focus }) => list === null && focus.includes('unfold'), 'the list folded, with the keys on what brings it back');
    assert.equal(folded.menu, 'Plan de la despedida', 'its name opens the others');
    await eventually(() => JSON.parse(readFileSync(path.join(space, '.vivarium/space.json'), 'utf8')).layout, (layout) => layout?.conversations === false, { message: 'the space remembers it' });
    await click(browser, 'vv-chat-header .unfold');
    await waitFor(browser, ({ list, focus }) => list?.length === 4 && focus.includes('fold'), 'the list back');
  }));

test('chat-list-2 · with no conversations the chat has the whole panel', () =>
  withConversations({ rows: [] }, async (browser) => {
    await widen(browser);
    const { list, menu, unfold } = await waitFor(browser, (shown) => shown.menu !== null, 'the chat');
    assert.deepEqual({ list, menu, unfold }, { list: null, menu: 'Nueva conversación', unfold: false });
  }));
