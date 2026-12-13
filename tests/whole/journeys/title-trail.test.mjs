// gdd:trail-1 — The title bar's trail «space / work / where» leads back, and the open work view is marked.
import assert from 'node:assert/strict';
import path from 'node:path';
import { test } from 'node:test';
import { sizeViewport } from '../support/design-page.mjs';
import { mentionSpace, openMentionApp } from '../support/mentions.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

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
}));

const marked = (browser) => browser.execute(() => [...document.querySelectorAll('header nav ki-button')]
  .filter((button) => button.getAttribute('aria-current') === 'page')
  .map((button) => ({ label: button.textContent.trim(), selected: button.hasAttribute('selected') || button.selected === true })));

test('trail-1 · the work level returns from the map to the same open part, and the last level is not a link', () => inPart(async (browser, folder) => {
  const before = await trail(browser);
  assert.deepEqual(before.levels.map((level) => level.text).slice(0, 2), [folder, 'Tidewater']);
  assert.equal(before.editor, 'Parte (II)');
  await page(browser, 'click', 'Mapa', 'titleBar');
  const inMap = await eventually(() => trail(browser), (shown) => shown.levels.length === 3 && shown.levels[2].text.startsWith('Mapa'), { message: 'the map crumb' });
  assert.deepEqual(inMap.levels.map((level) => level.link), [true, true, false]);
  assert.equal(inMap.levels[2].current, 'page');
  assert.equal(inMap.editor, null, 'the editor is not on screen in the map');
  await browser.execute(() => document.querySelector('header .level.work').click());
  const back = await eventually(() => trail(browser), (shown) => shown.editor === 'Parte (II)', { message: 'the same part is open again' });
  assert.equal(back.levels.length, 3, 'the trail names the part again');
  assert.ok(back.levels[2].text.includes('Parte (II)'), back.levels[2].text);
}));

test('trail-2 · the space level opens the library from a work-wide view', () => inPart(async (browser) => {
  await page(browser, 'click', 'Canon', 'titleBar');
  await eventually(() => trail(browser), (shown) => shown.levels[2]?.text === 'Canon', { message: 'the canon crumb' });
  await browser.execute(() => document.querySelector('header .level.space').click());
  await waitForLibrary(browser, 'Tidewater');
}));

test('trail-3 · the open view is marked in the bar and pressing it again returns to the editor', () => inPart(async (browser) => {
  assert.deepEqual(await marked(browser), [], 'nothing is marked while writing');
  for (const view of ['Mapa', 'Cronología', 'Canon', 'Calendario', 'Métricas']) {
    await page(browser, 'click', view, 'titleBar');
    await eventually(() => marked(browser), (found) => found.length === 1 && found[0].label === view, { message: `${view} marked` });
    assert.equal((await marked(browser))[0].selected, true, `${view} shows the selected state`);
    await page(browser, 'click', view, 'titleBar');
    await eventually(() => browser.execute(() => document.querySelector('main.pane h1')?.textContent.trim()), (title) => title === 'Parte (II)', { message: `${view} toggled off` });
    assert.deepEqual(await marked(browser), []);
  }
}));

test('trail-4 · the work title is whole while there is room, and each level keeps its full text as the tooltip', () => inPart(async (browser) => {
  const shown = await trail(browser);
  // The bar is full at 1440: the space and the place give way first, the work's title does not.
  assert.equal(shown.levels[1].clipped, false, `the work title is not cut at 1440 wide: ${shown.levels[1].widths}`);
  for (const level of shown.levels) {
    assert.ok(level.title, `${level.text} has its tooltip`);
  }
  await sizeViewport(browser, 900, 700);
  const narrow = await eventually(() => trail(browser), (value) => value.levels.length === 3, { message: 'the narrow trail' });
  assert.ok(narrow.levels.every((level) => level.title && level.title.length >= level.text.length - 1), 'the tooltip keeps the full text');
}));
