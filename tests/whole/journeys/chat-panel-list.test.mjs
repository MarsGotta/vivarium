// The list of conversations beside the chat of a wide panel (owner decision, 24 December 2026): it folds, it is remembered as she left
// it, and with nothing to list it takes no room. What the specification lets her do with a conversation (rename it, pin it, delete it)
// is there from the panel too, in its row and under its name.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { CONVERSATIONS, rowAction, SEVERAL, withConversations } from '../support/chat-window.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { eventually } from '../support/ui.mjs';

const panel = (browser) => browser.execute(() => {
  const chat = document.querySelector('vv-panel vv-chat');
  const seen = (selector) => { const item = chat?.querySelector(selector); return item?.checkVisibility() ? item : null; };
  return {
    width: chat?.offsetWidth ?? 0,
    list: seen('nav') ? [...chat.querySelectorAll('nav .name')].map((row) => row.textContent.trim()) : null,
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

/** Opens what hangs from the name of the narrow panel and chooses `action` there; gives what it offers. */
async function fromTheName(browser, action) {
  await browser.execute(() => document.querySelector('vv-panel #chat-conversations').click());
  return eventually(() => browser.execute((action) => {
    const menu = document.querySelector('vv-panel vv-conversation-pick ki-menu');
    const items = menu?.open ? [...menu.querySelectorAll('ki-menu-item')] : [];
    const chosen = items.find((item) => item.textContent.trim() === action)?.shadowRoot.querySelector('[part~=item]');
    chosen?.click();
    return chosen ? items.map((item) => item.textContent.trim()) : null;
  }, action), Boolean, { message: `«${action}» under the name` });
}

/** What the field with the name has, once the keys are in it. */
const naming = (browser, inside) => eventually(() => browser.execute((inside) => {
  const field = document.querySelector(`vv-panel ${inside} input`);
  return field && document.activeElement === field ? field.value : null;
}, inside), (value) => value !== null, { message: 'the name as a field' });
const answer = (browser, key, value) => browser.execute((key, value) => {
  const field = document.activeElement;
  if (value) field.value = value;
  field.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true }));
}, key, value ?? null);

test('chat-list-3 · a conversation takes another name and stays on top from the panel, under its name and in its row', () =>
  withConversations({}, async (browser, { space }) => {
    const [open, other] = SEVERAL;
    const saved = ({ id }) => JSON.parse(readFileSync(path.join(space, CONVERSATIONS, `${id}.json`), 'utf8'));
    await waitFor(browser, ({ menu }) => menu === open.title, 'the narrow panel');
    const offered = await fromTheName(browser, 'Cambiar el nombre');
    assert.deepEqual(offered, [...SEVERAL.map(({ title }) => title), 'Nueva conversación', 'Cambiar el nombre', 'Fijar arriba', 'Guardar como nota en el Cuaderno', 'Eliminar…']);
    assert.equal(await naming(browser, 'vv-chat-header'), open.title);
    await answer(browser, 'Enter', 'La despedida');
    await waitFor(browser, ({ menu, focus }) => menu === 'La despedida' && focus.includes('pick'), 'the new name, with the keys on it');
    await eventually(() => saved(open).title, (title) => title === 'La despedida', { message: 'kept in its file' });
    await widen(browser);
    await rowAction(browser, other.title, 'Fijar arriba');
    await waitFor(browser, ({ list }) => list?.[0] === other.title, 'the other one on top');
    assert.equal(saved(other).pinned, true);
    await rowAction(browser, other.title, 'Cambiar el nombre');
    assert.equal(await naming(browser, 'nav'), other.title);
    await answer(browser, 'Escape');
    await waitFor(browser, ({ list }) => list?.join() === [other.title, 'La despedida', SEVERAL[2].title, SEVERAL[3].title].join(), 'the name as it was');
    assert.equal(saved(other).title, other.title);
  }));
