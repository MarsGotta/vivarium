import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from './app.mjs';
import { openSettings } from './appearance.mjs';
import { PART_2 } from './paths.mjs';
import { ROOTS } from './roots.mjs';
import { bytes, git, makeSpace, removeSpace, splitBranch } from './space.mjs';
import { eventually, openBranch, openWork, page } from './ui.mjs';

export const SETTINGS = '.vivarium/space.json';
export const WORD = 'tristesa';
export const FIRST = 'Iris vio a Calloway y la vigía dijo: «Sí».';
export const BODY = `${FIRST}\n\n—Sí, 🪶 **una** tristesa.\n\nOtra tristesa.\n`;
export const MATCHING = 'Iris vio a Calloway y la vigi\u0301a dijo: «Sí». Otra vigia y otra Iriszal.';

export function writeDictionary(space, words) {
  const file = path.join(space, SETTINGS);
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, JSON.stringify({ spelling: { words } }));
}

export function spellingSpace(t, body = BODY, gitRepo = true) {
  const space = makeSpace({ additions: [['roots', ROOTS]], gitRepo: false });
  t.after(() => removeSpace(space));
  const parts = splitBranch(bytes(space, PART_2));
  writeFileSync(path.join(space, PART_2), Buffer.concat([parts.bom, Buffer.from(`${parts.frontMatter}\n${body}`)]));
  if (gitRepo) {
    git(space, 'init', '-q', '-b', 'main');
    git(space, 'add', '-A');
    git(space, 'commit', '-qm', 'Prepared spelling space');
  }
  return space;
}

export async function spellingApp(t, space, options = {}) {
  const app = await launchApp(space, {
    ...options,
    env: { VIVARIUM_DEBUG_SPELLING: 'vio a y la dijo sí una otra tristeza', ...options.env },
  });
  let closing;
  const close = () => closing ??= app.close();
  t.after(close);
  return { ...app, close };
}

export async function openSpellingPart(browser, word = WORD) {
  await openWork(browser);
  await openBranch(browser, 'Parte (II)');
  await eventually(() => page(browser, 'shownText', 'editor'), (text) => text.includes(word));
}

export async function openSpellingSettings(browser) {
  await eventually(() => page(browser, 'find', 'Ajustes', 'library'), (hits) => hits.length > 0,
    { message: 'the library Settings control' });
  await openSettings(browser, 'Ortografía');
  await page(browser, 'click', 'Ortografía');
  await eventually(() => page(browser, 'find', 'Añadir una palabra', 'editor'), (hits) => hits.length > 0,
    { message: 'the dictionary input in Settings' });
}

export function markedWords(browser) {
  return browser.execute(() => [...document.querySelectorAll('.vv-prose [data-spelling]')].map((node) => node.textContent));
}

/** `timeout` is longer where the report comes from macOS's own checker, a separate process that can answer late on a busy machine. */
export function waitForMarks(browser, expected, { timeout = 10_000 } = {}) {
  return eventually(() => markedWords(browser), (actual) => JSON.stringify(actual) === JSON.stringify(expected),
    { timeout, message: `spelling underlines for ${JSON.stringify(expected)}` });
}
