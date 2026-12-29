// gdd:E75 — While a screen waits it shows the shape CargaPantallas draws for it: as many gaps as the drawing has, in its grey, and
// nothing that reads as words; and the foot says of saving what EstadosCarga draws. How long each wait lasts and what a button does
// are in the journeys.
import assert from 'node:assert/strict';
import { chmodSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { inMaps } from '../support/maps.mjs';
import { PART_2 } from '../support/paths.mjs';
import { makePublishSpace, openPart2, publishEnv } from '../support/publish.mjs';
import { openRoot } from '../support/roots.mjs';
import { boards } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openView, page, typeAtEnd, waitForLibrary } from '../support/ui.mjs';
import { slow } from '../support/waits.mjs';

/** The gaps of a cell of the board: its sidebar is drawn with thin strokes of its own, not with gaps. */
async function drawn(renderer, board, title) {
  const view = await renderer.render(board);
  return view.page.evaluate((title) => {
    const cell = [...document.querySelectorAll('.gi-cell')].find((item) => item.firstElementChild.textContent.trim() === title);
    // A gap of no width is the space between two paragraphs, not a gap.
    const gaps = [...cell.querySelectorAll('.vv-sk')].filter((gap) => gap.style.width !== '0px' && gap.style.width !== '0');
    return { count: gaps.length, colour: getComputedStyle(gaps[0]).backgroundColor };
  }, title);
}

/** The gaps the app shows inside `selector`, once they are there. */
function shown(browser, selector) {
  return eventually(() => browser.execute((selector) => {
    const gaps = [...document.querySelectorAll(`${selector} .vv-sk`)];
    const host = document.querySelector(`${selector} vv-skeleton`);
    return gaps.length ? { count: gaps.length, colour: getComputedStyle(gaps[0]).backgroundColor, silent: host.getAttribute('aria-hidden') } : null;
  }, selector), Boolean, { message: `the gaps of ${selector}`, timeout: 4000 });
}

/** CargaPantallas has no dark twin: in the dark only the shape is compared, the grey being the same token. */
function same(app, board, what, appearance) {
  const colour = appearance === 'light' ? board.colour : app.colour;
  assert.deepEqual(app, { count: board.count, colour, silent: 'true' }, what);
}

const board = 'CargaPantallas';

for (const appearance of ['light', 'dark']) {
  test(`E75 · the map, «Quién sabe qué» and a root wait in their drawn shapes, in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const map = await drawn(renderer, board, 'Mapa');
      const grid = await drawn(renderer, board, 'Quién sabe qué');
      const root = await drawn(renderer, board, 'Raíz');
      await inMaps(async (browser) => {
        await sizeViewport(browser, 1440, 900);
        await slow(browser, 'work_map', 3000);
        await openView(browser, 'Mapa');
        same(await shown(browser, 'vv-map'), map, 'the map', appearance);
        await slow(browser, 'who_knows', 3000);
        await openView(browser, 'Descubrimientos');
        // The view's own heading is already there while the table is on its way, so the drawing's gap for the title has no place.
        same(await shown(browser, 'vv-who-knows'), { ...grid, count: grid.count - 1 }, '«Quién sabe qué»', appearance);
        await slow(browser, 'open_root', 3000);
        await page(browser, 'click', 'Raíces', 'navigator');
        const opening = openRoot(browser, 'Nora Vance');
        same(await shown(browser, 'vv-place-wait'), root, 'a root', appearance);
        await opening;
      }, { appearance });
    } finally {
      await renderer.close();
    }
  });

  test(`E75 · a work that takes its time to open waits in the drawn shape of the page, in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    const space = makePublishSpace();
    let app;
    try {
      const part = await drawn(renderer, board, 'Escribir');
      app = await launchApp(space, { appearance, env: publishEnv() });
      const { browser } = app;
      await waitForLibrary(browser, 'Tidewater');
      await slow(browser, 'open_work', 3000);
      await page(browser, 'click', 'Tidewater', 'library');
      same(await shown(browser, 'vv-opening-work main'), part, 'the page of a part', appearance);
    } finally {
      await app?.close();
      removeSpace(space);
      await renderer.close();
    }
  });
}

/** EstadosCarga «Guardar»: the save that is done and the one that failed, at the foot of the window. */
const withPart = async (appearance, work) => {
  const space = makePublishSpace();
  const folder = path.dirname(path.join(space, PART_2));
  let app;
  try {
    app = await launchApp(space, { appearance, env: publishEnv() });
    await openPart2(app.browser);
    await work({ browser: app.browser, folder });
  } finally {
    chmodSync(folder, 0o755);
    await app?.close();
    removeSpace(space);
  }
};

const saves = async ({ browser }) => {
  await typeAtEnd(browser, -1, ' Una.');
  await eventually(() => browser.execute(() => document.querySelector('vv-save-state').textContent.trim()), (words) => words === 'Guardado', { message: 'saved', timeout: 8000 });
};

const fails = async ({ browser, folder }) => {
  chmodSync(folder, 0o555);
  await typeAtEnd(browser, -1, ' Dos.');
  await eventually(() => browser.execute(() => document.querySelector('vv-save-state').textContent), (words) => words.includes('Sin guardar'), { message: 'the save that failed', timeout: 8000 });
};

const GUARDAR = { board: 'EstadosCarga', cell: 'Guardar', within: 'vv-save-state' };

const BAR = 'the foot is drawn at 12 in the third ink on PropEstado, a whole screen, which wins over this cell';

boards('E75 · what the foot says of saving', withPart, [
  { go: saves, ...GUARDAR, least: 1, but: { Guardado: BAR } },
  { go: fails, ...GUARDAR, least: 2, but: { 'Sin guardar ·': BAR } },
]);
