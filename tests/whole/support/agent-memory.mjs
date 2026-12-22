// What the journeys and design tests of «Por revisar» share: a chat space with the fake Claude, the memory panel and the tray as the author uses them.
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { makeChatSpace } from './chat.mjs';
import { fakeClaude, waitForText } from './claude-review.mjs';
import { openComments } from './review-comments.mjs';
import { removeSpace } from './space.mjs';
import { eventually, page } from './ui.mjs';

export const AGENT = '.vivarium/agent';
export const WORK_AGENT = `tidewater/${AGENT}`;

export const put = (space, relative, text) => {
  mkdirSync(path.dirname(path.join(space, relative)), { recursive: true });
  writeFileSync(path.join(space, relative), text);
};
export const read = (space, relative) => readFileSync(path.join(space, relative), 'utf8');
export const lines = (space, relative) => read(space, relative).split('\n').filter(Boolean).map((line) => JSON.parse(line));

/** A chat space with the fake Claude, the app open on Part 2 and the chat panel showing. */
export async function withTeam({ review = 'success', seed = () => {}, additions = [], appearance, env = {} } = {}, body) {
  const space = makeChatSpace([['skills', 'skills'], ...additions]);
  seed(space);
  const claude = fakeClaude({ review });
  let app;
  try {
    app = await launchApp(space, { env: { ...claude.env, ...env }, appearance });
    await openComments(app.browser);
    await page(app.browser, 'click', 'Chat', 'panel');
    await waitForText(app.browser, 'Nueva conversación', 'panel');
    await body(app.browser, space, claude);
  } catch (error) {
    if (claude.saw('error')) throw new Error(claude.read('error'), { cause: error });
    throw error;
  } finally {
    await app?.close();
    claude.close();
    removeSpace(space);
  }
}

/** Clicks the element of `css` whose words are `label`. */
export const clickIn = (browser, selector, label) => browser.execute((css, text) => {
  const found = [...document.querySelectorAll(css)].find((item) => item.textContent.trim() === text);
  if (!found) throw new Error(`no ${css} called ${text}`);
  found.click();
}, selector, label);

export async function openMemory(browser) {
  await browser.execute(() => document.querySelector('#chat-memory').click());
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-memory-panel vv-memory-overview'))), Boolean, { message: 'the memory panel' });
}

/** Opens the tray from the quiet entry of the chat header. */
export async function openTrayFromChat(browser) {
  await browser.execute(() => document.querySelector('#chat-tray').click());
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-memory-tray'))), Boolean, { message: 'the tray' });
}

/** The tray's cards as the author reads them. */
export const trayCards = (browser) => browser.execute(() => [...document.querySelectorAll('vv-tray-card')].map((card) => ({
  chips: [...card.querySelectorAll('ki-badge')].map((badge) => badge.textContent.trim()),
  title: card.querySelector('.name')?.textContent.trim() ?? '',
  blocks: [...card.querySelectorAll('.block')].map((block) => block.textContent.trim()),
  notes: [...card.querySelectorAll('.vv-meta')].map((note) => note.textContent.replace(/\s+/g, ' ').trim()),
  buttons: [...card.querySelectorAll('ki-button')].map((button) => button.textContent.trim()),
})));

export const waitForCards = (browser, count) => eventually(() => trayCards(browser), (cards) => cards.length === count, { message: `${count} card(s) in the tray` });

/** Presses a button of the card at `index`. */
export const pressInCard = (browser, index, label) => browser.execute((at, text) => {
  const card = document.querySelectorAll('vv-tray-card')[at];
  const button = [...card.querySelectorAll('ki-button')].find((item) => item.textContent.trim() === text);
  if (!button) throw new Error(`no button ${text} in card ${at}`);
  button.click();
}, index, label);

/** Writes in the textarea of the card being edited. */
export const typeInCard = (browser, index, text) => browser.execute((at, value) => {
  const field = document.querySelectorAll('vv-tray-card')[at].querySelector('ki-textarea').shadowRoot.querySelector('textarea');
  field.focus();
  field.value = value;
  field.dispatchEvent(new Event('input', { bubbles: true, composed: true }));
}, index, text);

/** The first and only conversation's file name, once the chat has kept one. */
export function conversationId(space) {
  const folder = path.join(space, 'tidewater/.vivarium/conversations');
  return existsSync(folder) ? readdirSync(folder).find((name) => name.endsWith('.json'))?.replace(/\.json$/, '') : undefined;
}

/** Puts `x-vivarium-context` in the header of a root file. */
export function setContext(space, relative, state) {
  const file = path.join(space, relative);
  const source = readFileSync(file, 'utf8');
  writeFileSync(file, source.replace(/^---\n/, `---\nx-vivarium-context: ${state}\n`));
}
