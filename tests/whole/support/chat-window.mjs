import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { makeChatSpace } from './chat.mjs';
import { fakeClaude } from './claude-review.mjs';
import { launchApp } from './app.mjs';
import { openComments } from './review-comments.mjs';
import { git, removeSpace } from './space.mjs';
import { press } from './text-menu.mjs';
import { eventually, page } from './ui.mjs';

export const CONVERSATIONS = 'tidewater/.vivarium/conversations';
/** ⇧⌘J, as the page hears it. */
export const WHOLE = { key: 'J', code: 'KeyJ', metaKey: true, shiftKey: true };
const PART = { id: 'manuscript/episode-3/part-2.md', label: 'Parte (II)' };
const DAY = 24 * 60 * 60 * 1000;

const turn = (id, question, answer, branch = PART) => ({
  id, branch, quote: null, question, model: 'claude-fixture', reading: ['Parte (II)'], answer, stage: 'done', resetAt: null, proposals: [], branchProposals: [], sent: null,
});

/** A conversation as Vivarium keeps it, last written `days` ago; `turns` holds its questions and answers. */
export const conversation = (id, title, days, turns, more = {}) => ({
  version: 1, id, title, updatedAt: new Date(Date.now() - days * DAY - 1000).toISOString(), model: null, turns: turns.map(([question, answer], at) => turn(`${id}-${at}`, question, answer)), ...more,
});

const WORDS = 'La marea baja y el muelle se queda en silencio, con las barcas apoyadas en el barro y la campana quieta. ';

/** Four conversations of different days, the newest long enough to go up and down in it. */
export const SEVERAL = [
  conversation('aaaaaaaa-0000-4000-8000-000000000001', 'Plan de la despedida', 0,
    Array.from({ length: 14 }, (_, at) => [`Pregunta número ${at + 1}`, `Respuesta número ${at + 1}. ${WORDS.repeat(3)}`])),
  conversation('aaaaaaaa-0000-4000-8000-000000000002', 'La noche del faro', 3, [['¿Quién enciende la luz?', 'La enciende Theo, con una bicicleta apoyada en la puerta.']]),
  conversation('aaaaaaaa-0000-4000-8000-000000000003', 'Nombres para la barca', 4, [['¿Cómo se llama la barca?', 'Puede llamarse como la campana.']]),
  conversation('aaaaaaaa-0000-4000-8000-000000000004', 'El tono del prólogo', 40, [['¿Suena distante?', 'Suena sereno.']]),
];

/** The app open on the part of the fixtures with the chat in the panel, on a space that already holds `rows`. */
export async function withConversations({ rows = SEVERAL, review = 'success', state = 'connected', appearance, env = {} } = {}, body) {
  const space = makeChatSpace();
  mkdirSync(path.join(space, CONVERSATIONS), { recursive: true });
  for (const row of rows) writeFileSync(path.join(space, CONVERSATIONS, `${row.id}.json`), JSON.stringify(row, null, 2));
  if (rows.length) {
    git(space, 'add', '-A');
    git(space, 'commit', '-q', '-m', 'Conversations');
  }
  const claude = fakeClaude({ state, review });
  let app;
  try {
    app = await launchApp(space, { appearance, env: { ...claude.env, ...env } });
    await openComments(app.browser);
    await page(app.browser, 'click', 'Chat', 'panel');
    await body(app.browser, { space, claude });
  } catch (error) {
    if (claude.saw('error')) throw new Error(claude.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

/** What the chat of the whole window shows; null while it is closed. */
export const whole = (browser) => browser.execute(() => {
  const at = document.querySelector('vv-chat-window');
  if (!at) return null;
  const words = (element) => element?.innerText.replace(/\s+/g, ' ').trim() ?? null;
  const seen = (selector) => [...at.querySelectorAll(selector)].filter((one) => one.checkVisibility());
  const list = at.querySelector('vv-conversation-list');
  const field = at.querySelector('ki-prompt-input')?.shadowRoot?.querySelector('textarea');
  return {
    title: words(at.querySelector('.pick-title')),
    list: list && [...list.querySelector('.rows').children].flatMap((one) => (one.matches('.age') ? [`# ${words(one)}`] : one.matches('vv-conversation-row') ? [one.querySelector('.name, input')] : []))
      .map((one) => (typeof one === 'string' ? one : one.matches('input') ? `[${one.value}]` : `${one.querySelector('ki-icon') ? '^ ' : ''}${words(one)}`)),
    current: words(list?.querySelector('[aria-current] .name')),
    nothing: words(seen('.nothing')[0]),
    over: at.classList.contains('over'),
    welcome: words(seen('.empty strong')[0]),
    starters: seen('.empty ki-button').map(words),
    saved: words(seen('.saved')[0]),
    without: words(seen('.without')[0]),
    tag: words(at.querySelector('.composer .branch')),
    draft: field?.value ?? null,
    caret: field ? [field.selectionStart, field.selectionEnd] : null,
    writing: Boolean(field && field.getRootNode().activeElement === field && document.activeElement === field.getRootNode().host),
    toEnd: seen('.end').length > 0,
    thread: words(at.querySelector('.turns')),
    answers: [...at.querySelectorAll('ki-markdown')].map((one) => one.srcText),
    waits: seen('vv-wait vv-skeleton').length > 0,
  };
});

export const seenWhole = (browser, held, message) => eventually(() => whole(browser), (shown) => shown !== null && held(shown), { interval: 60, message });

/** The chat goes to the whole window with the button of the panel. */
export async function enlarge(browser) {
  await eventually(() => browser.execute(() => {
    const button = document.querySelector('vv-chat-header #chat-enlarge')?.shadowRoot?.querySelector('button');
    button?.click();
    return Boolean(button);
  }), Boolean, { message: 'the button that enlarges the chat' });
  return seenWhole(browser, () => true, 'the chat at the whole window');
}

export const waitForPanelChat = (browser) => eventually(() => browser.execute(() => {
  const panel = document.querySelector('vv-panel vv-chat');
  return !document.querySelector('vv-chat-window') && Boolean(panel?.checkVisibility());
}), Boolean, { message: 'the chat back in the panel' });

export const pressWhole = (browser) => press(browser, WHOLE);

/** Clicks what has this name in the chat of the whole window, or in the question about a conversation. */
export const clickWhole = (browser, name) => eventually(() => browser.execute((name) => {
  const found = [...document.querySelectorAll('vv-chat-window :is(button, ki-button, ki-icon-button)')]
    .find((one) => one.checkVisibility() && (one.getAttribute('label') ?? one.getAttribute('aria-label') ?? one.textContent).trim() === name);
  const button = found?.shadowRoot?.querySelector('button') ?? found;
  if (!button || button.disabled) return false;
  button.click();
  return true;
}, name), Boolean, { message: `«${name}» in the chat` });

/** Opens the conversation with this name from the list. */
export const openRow = (browser, title) => browser.execute((title) => {
  [...document.querySelectorAll('vv-conversation-row')].find((row) => row.querySelector('.name')?.textContent.trim() === title).querySelector('button.row').click();
}, title);

/** The menu of a conversation, with the right button over its row, and the action chosen there. */
export async function rowAction(browser, title, action) {
  await browser.execute((title) => {
    const row = [...document.querySelectorAll('vv-conversation-row')].find((one) => one.querySelector('.name')?.textContent.trim() === title);
    row.querySelector('button.row').dispatchEvent(new MouseEvent('contextmenu', { bubbles: true, cancelable: true, button: 2 }));
  }, title);
  const items = await eventually(() => browser.execute(() => {
    const menu = [...document.querySelectorAll('vv-conversation-row ki-menu')].find((one) => one.open);
    return menu ? [...menu.querySelectorAll('ki-menu-item')].map((item) => item.textContent.trim()) : null;
  }), Boolean, { message: 'the menu of the conversation' });
  if (action) {
    await browser.execute((action) => {
      const menu = [...document.querySelectorAll('vv-conversation-row ki-menu')].find((one) => one.open);
      [...menu.querySelectorAll('ki-menu-item')].find((item) => item.textContent.trim() === action).shadowRoot.querySelector('[part~=item]').click();
    }, action);
  }
  return items;
}

export const searchFor = (browser, words) => browser.execute((words) => {
  const field = document.querySelector('vv-conversation-list .search input');
  field.focus();
  field.value = words;
  field.dispatchEvent(new Event('input', { bubbles: true }));
}, words);

/** The words at the top of the conversation, wherever it shows: which piece, and how far into it. */
export const readingAt = (browser) => browser.execute(() => {
  const box = document.querySelector('vv-chat-window .thread, vv-panel vv-chat .thread');
  const top = box.getBoundingClientRect().top;
  const pieces = [...box.querySelector('.turns').children];
  const at = pieces.findIndex((one) => one.getBoundingClientRect().bottom > top);
  return { piece: at, words: pieces[at]?.textContent.trim().slice(0, 40) ?? null, below: Math.round(box.scrollHeight - box.clientHeight - box.scrollTop) };
});

/** The conversation goes to the piece `at`, as she does with the wheel, and the page has heard it. */
export async function readUp(browser, at) {
  await browser.execute((at) => {
    const box = document.querySelector('vv-chat-window .thread, vv-panel vv-chat .thread');
    window.__moved = false;
    box.addEventListener('scroll', () => (window.__moved = true), { once: true });
    box.dispatchEvent(new WheelEvent('wheel', { bubbles: true }));
    box.scrollTop += box.querySelector('.turns').children[at].getBoundingClientRect().top - box.getBoundingClientRect().top + 4;
  }, at);
  await eventually(() => browser.execute(() => window.__moved), Boolean, { interval: 50, message: 'the conversation moved' });
}
