// gdd:trail-1 — The title bar's trail «work / section / place» leads back, and the lateral marks the open work view.
import assert from 'node:assert/strict';
import path from 'node:path';
import { test } from 'node:test';
import { sizeViewport } from '../support/design-page.mjs';
import { mentionSpace, openMentionApp } from '../support/mentions.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openView, page, pressSpaceCrumb, waitForLibrary } from '../support/ui.mjs';

async function inPart(run) {
  const space = mentionSpace();
  const app = await openMentionApp(space);
  try {
    await sizeViewport(app.browser, 1440, 900);
    await run(app.browser, path.basename(space));
  } finally {
    await app.close();
    removeSpace(space);
  }
}

const trail = (browser) => browser.execute(() => ({
  levels: [...document.querySelectorAll('header .trail .level')].map((level) => ({
    text: level.textContent.trim(), title: level.getAttribute('title'), link: level.localName === 'button', current: level.getAttribute('aria-current'),
    clipped: level.scrollWidth > level.clientWidth, widths: [level.scrollWidth, level.clientWidth],
  })),
  editor: [...document.querySelectorAll('main.pane h1')].find((title) => title.getClientRects().length)?.textContent.trim() ?? null,
  fold: document.querySelector('header .trail .fold')?.getAttribute('aria-label') ?? null,
}));

/** The entries of the lateral that say they are the place the author is in. */
const marked = (browser) => browser.execute(() => [...document.querySelectorAll('nav[aria-label="Navegador del árbol"] [aria-current="page"]')]
  .filter((entry) => entry.getClientRects().length && !entry.closest('[role="tree"]') && !entry.closest('.vv-seg'))
  .map((entry) => entry.textContent.trim()));

test('trail-1 · the work level returns from the map to the same open part, and the last level is not a link', () => inPart(async (browser) => {
  const before = await trail(browser);
  assert.deepEqual(before.levels.map((level) => level.text), ['Tidewater', 'Episodio 3', 'Capítulo 5', 'Parte (II)'], 'the work, then the way to the part');
  assert.equal(before.editor, 'Parte (II)');
  await openView(browser, 'Mapa');
  const inMap = await eventually(() => trail(browser), (shown) => shown.levels.length === 3 && shown.levels[2].text.startsWith('Mapa'), { message: 'the map crumb' });
  assert.deepEqual(inMap.levels.map((level) => level.text).slice(0, 2), ['Tidewater', 'Raíces']);
  assert.deepEqual(inMap.levels.map((level) => level.link), [true, false, false]);
  assert.equal(inMap.levels[2].current, 'page');
  assert.equal(inMap.editor, null, 'the editor is not on screen in the map');
  await browser.execute(() => document.querySelector('header .level.work').click());
  const back = await eventually(() => trail(browser), (shown) => shown.editor === 'Parte (II)', { message: 'the same part is open again' });
  assert.equal(back.levels.length, 4, 'the trail names the part again');
  assert.ok(back.levels[3].text.includes('Parte (II)'), back.levels[3].text);
}));

test('trail-2 · the author space menu at the foot of the lateral opens the library from a work-wide view', () => inPart(async (browser) => {
  await openView(browser, 'Canon');
  await eventually(() => trail(browser), (shown) => shown.levels[2]?.text === 'Canon', { message: 'the canon crumb' });
  await pressSpaceCrumb(browser);
  await waitForLibrary(browser, 'Tidewater');
}));

test('trail-3 · the lateral stays beside every view of the work and marks the one that is open', () => inPart(async (browser) => {
  assert.deepEqual(await marked(browser), [], 'no view is marked while writing');
  for (const view of ['Mapa', 'Cronología', 'Canon', 'Calendario', 'Métricas']) {
    const entry = view === 'Calendario' ? 'Entregas' : view;
    await openView(browser, view);
    await eventually(() => marked(browser), (found) => found.includes(entry), { message: `${entry} marked in the lateral` });
    assert.equal((await page(browser, 'find', 'Ramas', 'navigator')).length, 1, `the lateral is still on screen in ${view}`);
  }
  // Going back to the writing takes the lateral to the branches again.
  await page(browser, 'click', 'Ramas', 'navigator');
  await page(browser, 'click', 'Parte (II)', 'navigator');
  await eventually(() => browser.execute(() => document.querySelector('main.pane h1')?.textContent.trim()), (title) => title === 'Parte (II)', { message: 'the part opens in the centre again' });
}));

test('trail-4 · the work title is whole while there is room, and each level keeps its full text as the tooltip', () => inPart(async (browser) => {
  const shown = await trail(browser);
  // The bar is full at 1440: the levels of the middle give way first, the work's title does not.
  assert.equal(shown.levels[0].clipped, false, `the work title is not cut at 1440 wide: ${shown.levels[0].widths}`);
  for (const level of shown.levels) {
    assert.ok(level.title, `${level.text} has its tooltip`);
  }
  await sizeViewport(browser, 900, 700);
  // Corrected for S8 of the second review: in a narrow window the levels in the middle fold whole into «…», which names
  // them in its tooltip, instead of each being cut; the place that is open keeps its words.
  const narrow = await eventually(() => trail(browser), (value) => value.levels.length === 2 && value.fold !== null, { message: 'the narrow trail' });
  assert.ok(narrow.levels.every((level) => level.title && level.title.length >= level.text.length - 1), 'the tooltip keeps the full text');
  assert.equal(narrow.levels.at(-1).clipped, false, 'the open place is whole');
  assert.ok(narrow.fold.length > 0, 'the folded levels are named');
}));
