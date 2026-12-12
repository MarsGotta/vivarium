// The prepared space of character function and of setups and payoffs: Tidewater with five parts of one chapter that
// name Iris and Nora (Nora appears in all five and moves nothing in any), the arc "El deshielo" that the outline announces
// and that only the first part advances, the thread "La carta" paid in one scene, and the thread "La llave" planted once.
import { launchApp } from './app.mjs';
import { makeSpace, removeSpace, snapshot } from './space.mjs';
import { eventually, page } from './ui.mjs';

export const PARTS = [1, 2, 3, 4, 5].map((n) => `tidewater/branches/ep3-harvest-festival/ch-05-iris/part-${n}.md`);
export const NORA = 'tidewater/roots/characters/nora.md';
export const IRIS = 'tidewater/roots/characters/iris.md';
export const ARC = 'tidewater/roots/arcs/deshielo.md';

export function functionSpace() {
  return makeSpace({ additions: [['story-function/tidewater', 'tidewater']] });
}

export const authorFiles = (space) => Object.fromEntries(Object.entries(snapshot(space)).filter(([name]) => !name.includes('/.vivarium/')));

export async function inFunction(run, options) {
  const space = functionSpace();
  let app;
  try {
    app = await launchApp(space, options);
    return await run(app.browser, space);
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
}

/** The text of what the story checks show, wherever they are drawn. */
export const storyCards = (browser) => browser.execute(() => [...document.querySelectorAll('vv-story-warnings .story-card')].map((card) => ({
  group: card.dataset.group,
  text: card.innerText.replace(/\s+/g, ' ').trim(),
  rows: card.querySelectorAll('.story-row').length,
})));

export const waitForStoryCards = (browser, groups) => eventually(() => storyCards(browser),
  (cards) => groups.every((group) => cards.some((card) => card.group === group)), { message: `the story cards ${groups.join(', ')}` });

/** The cells of the strip on the open root card. */
export const stripCells = (browser) => browser.execute(() => [...document.querySelectorAll('vv-function-strip .cell')].map((cell) => ({
  state: cell.dataset.state, title: cell.getAttribute('title'),
})));

export async function openPartAt(browser, label) {
  await page(browser, 'click', label, 'navigator');
}
