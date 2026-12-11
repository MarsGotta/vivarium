// What the checks of the language and craft features share: the prepared space whose part 2 holds the text a
// scenario needs, with the work's roots, and the menu of a misspelt word as the author reaches it.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { PART_2 } from './paths.mjs';
import { ROOTS } from './roots.mjs';
import { bytes, git, makeSpace, removeSpace, splitBranch } from './space.mjs';
import { eventually, openBranch, openWork, page } from './ui.mjs';

export const WORK = 'tidewater';
export const IGNORED = `${WORK}/.vivarium/spelling-ignored.json`;
export const SETTINGS = '.vivarium/space.json';
/** What the debug build's fixed dictionary knows, so the checker needs no Mac dictionary and the guesses are known. */
export const DICTIONARY = 'vio a y la dijo sí una otra tristeza tristes con que no era suya llegó me quedo';

/** A prepared space (a git repository, clean) whose part 2 holds `body` after its own front matter. */
export function languageSpace(t, body, { roots = true, extra = [] } = {}) {
  const space = makeSpace({ additions: roots ? [['roots', ROOTS]] : [], gitRepo: false });
  t.after(() => removeSpace(space));
  const parts = splitBranch(bytes(space, PART_2));
  writeFileSync(path.join(space, PART_2), Buffer.concat([parts.bom, Buffer.from(`${parts.frontMatter}\n${body}`)]));
  for (const [file, text] of extra) {
    mkdirSync(path.dirname(path.join(space, file)), { recursive: true });
    writeFileSync(path.join(space, file), text);
  }
  git(space, 'init', '-q', '-b', 'main');
  git(space, 'add', '-A');
  git(space, 'commit', '-qm', 'Prepared language space');
  return space;
}

/** Launches the app on `space` with the fixed dictionary of the debug build. */
export async function languageApp(t, space, options = {}) {
  const app = await launchApp(space, {
    ...options,
    env: { VIVARIUM_DEBUG_SPELLING: DICTIONARY, ...options.env },
  });
  let closing;
  const close = () => closing ??= app.close();
  t.after(close);
  return { ...app, close };
}

export async function openPart(browser, word) {
  await openWork(browser);
  await openBranch(browser, 'Parte (II)');
  await eventually(() => page(browser, 'shownText', 'editor'), (text) => text.includes(word));
}

/** Opens the spelling menu of the first marked word, as the right button does. */
export async function openSpellingMenu(browser, nth = 0) {
  await browser.execute((nth) => document.querySelectorAll('[data-spelling]')[nth].dispatchEvent(new MouseEvent('contextmenu', {
    bubbles: true, cancelable: true, button: 2,
  })), nth);
  return eventually(() => menuRows(browser), (rows) => rows.length > 0, { message: 'the spelling menu' });
}

/** The rows of the spelling menu with what the author sees of each: its words, its weight and whether a divider follows. */
export function menuRows(browser) {
  return browser.execute(() => {
    const menu = document.querySelector('.spelling-menu');
    return menu ? [...menu.querySelectorAll('[role="menuitem"]')].map((item) => ({
      text: item.textContent.trim(), bold: Number.parseInt(getComputedStyle(item).fontWeight, 10) >= 600,
    })) : [];
  });
}

export const dividers = (browser) => browser.execute(() => document.querySelectorAll('.spelling-menu [role="separator"]').length);
