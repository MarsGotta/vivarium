// The library as the author uses it: its cards, their menus, the notice at the foot and the windows.
import { fakeClaude } from './claude-review.mjs';
import { launchApp } from './app.mjs';
import { makeLibrary } from './library-space.mjs';
import { removeSpace } from './space.mjs';
import { eventually } from './ui.mjs';

/** Opens a library in the app for `run`. `later` writes in the space once the library is on screen. */
export async function inLibrary(run, { env = {}, later, ...options } = {}) {
  const space = makeLibrary(options);
  const fake = fakeClaude();
  let app;
  try {
    const open = async () => {
      await app?.close();
      app = await launchApp(space, { env: { ...fake.env, ...env } });
      await eventually(() => cards(app.browser), (names) => names.length >= 6, { timeout: 30_000, message: 'the cards of the library' });
      return app.browser;
    };
    const browser = await open();
    later?.(space);
    await run(browser, space, { home: app.home, reopen: open });
  } finally {
    await app?.close();
    fake.close();
    removeSpace(space);
  }
}

/** The names of the trees on screen, the large card first. */
export const cards = (browser) => browser.execute(() => [...document.querySelectorAll('vv-library vv-tree-card .work-open, vv-library vv-tree-card input')].map((name) => (name.value ?? '') || name.textContent.trim()));

/** Presses the first `selector` that starts with `text`. */
export const press = (browser, selector, text = '') => browser.execute((selector, text) => {
  const found = [...document.querySelectorAll(selector)].find((item) => item.textContent.trim().startsWith(text));
  if (!found) throw new Error(`nothing to press: ${selector} ${text}`);
  // A segment answers to the button inside it.
  (found.localName === 'ki-segment' ? found.shadowRoot.querySelector('button') : found).click();
}, selector, text);

/** What the state of a tree says on its card. */
export const stateOf = (browser, tree) => browser.execute((tree) => document.querySelector(`[data-tree="${tree}"] vv-tree-state .state`)?.textContent.trim() ?? null, tree);

/** Opens «Más acciones» of a tree, says what it offers and chooses `action`. */
export async function act(browser, tree, action) {
  await press(browser, `[data-tree="${tree}"] vv-tree-menu ki-icon-button`);
  return chooseIn(browser, `[data-tree="${tree}"] vv-tree-menu ki-menu`, action);
}

/** Opens the state of a tree and chooses another. */
export async function putState(browser, tree, state) {
  await press(browser, `[data-tree="${tree}"] vv-tree-state .state`);
  return chooseIn(browser, `[data-tree="${tree}"] vv-tree-state ki-menu`, state);
}

export async function chooseIn(browser, menu, item) {
  await eventually(() => browser.execute((menu) => document.querySelector(menu)?.open, menu), Boolean, { message: `the menu ${menu}` });
  const items = await browser.execute((menu) => [...document.querySelectorAll(`${menu} ki-menu-item`)].map((item) => item.textContent.trim()), menu);
  if (item) await press(browser, `${menu} ki-menu-item`, item);
  return items;
}

/** The notice at the foot: its words and whether it offers «Deshacer». */
export const notice = (browser) => browser.execute(() => {
  const toast = document.querySelector('vv-notices ki-toast');
  const undo = toast?.querySelector('ki-button');
  return toast ? { text: toast.textContent.replace(undo?.textContent ?? '', '').trim(), undo: Boolean(undo) } : null;
});

export const said = (browser, text) => eventually(() => notice(browser), (now) => now?.text.includes(text), { message: `the notice «${text}»` });

export const undo = (browser) => press(browser, 'vv-notices ki-button', 'Deshacer');

/** The window over the library: its title, its words and its buttons. */
export const dialog = (browser) => browser.execute(() => {
  const open = [...document.querySelectorAll('vv-library ki-dialog')].find((item) => item.open);
  return open ? {
    title: open.heading, words: open.innerText.replace(/\s+/g, ' ').trim(),
    buttons: [...open.querySelectorAll('.vv-dlg-f ki-button')].map((button) => button.textContent.trim()),
    focus: document.activeElement?.closest('ki-button')?.textContent.trim() ?? null,
  } : null;
});

/** The trees in the list by state: each group with its number and its trees. */
export const groups = (browser) => browser.execute(() => [...document.querySelectorAll('vv-library-trees .group')].map((group) => [
  group.getAttribute('aria-label'), group.querySelector('.count').textContent, [...group.querySelectorAll('.work-open')].map((name) => name.textContent.trim()),
]));
