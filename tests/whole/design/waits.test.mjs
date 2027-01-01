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
import { click, metricasSpace } from '../support/metricas.mjs';
import { makePublishSpace, openPart2, publishEnv } from '../support/publish.mjs';
import { openRoot } from '../support/roots.mjs';
import { boards, drawnIn } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openView, openWork, page, typeAtEnd, waitForLibrary } from '../support/ui.mjs';
import { slow } from '../support/waits.mjs';

/** The gaps of a cell of the board: its sidebar is drawn with thin strokes of its own, not with gaps. */
async function drawn(renderer, board, title, appearance) {
  const page = await drawnIn(renderer, board, appearance === 'dark');
  return page.evaluate((title) => {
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

function same(app, board, what) {
  assert.deepEqual(app, { ...board, silent: 'true' }, what);
}

const board = 'CargaPantallas';

for (const appearance of ['light', 'dark']) {
  test(`E75 · the map, «Quién sabe qué» and a root wait in their drawn shapes, in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const map = await drawn(renderer, board, 'Mapa', appearance);
      const grid = await drawn(renderer, board, 'Quién sabe qué', appearance);
      const root = await drawn(renderer, board, 'Raíz', appearance);
      await inMaps(async (browser) => {
        await sizeViewport(browser, 1440, 900);
        await slow(browser, 'work_map', 3000);
        await openView(browser, 'Mapa');
        same(await shown(browser, 'vv-map'), map, 'the map');
        await slow(browser, 'who_knows', 3000);
        await openView(browser, 'Descubrimientos');
        // The view's own heading is already there while the table is on its way, so the drawing's gap for the title has no place.
        same(await shown(browser, 'vv-who-knows'), { ...grid, count: grid.count - 1 }, '«Quién sabe qué»');
        await slow(browser, 'open_root', 3000);
        await page(browser, 'click', 'Raíces', 'navigator');
        const opening = openRoot(browser, 'Nora Vance');
        same(await shown(browser, 'vv-place-wait'), root, 'a root');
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
      const part = await drawn(renderer, board, 'Escribir', appearance);
      app = await launchApp(space, { appearance, env: publishEnv() });
      const { browser } = app;
      await waitForLibrary(browser, 'Tidewater');
      await slow(browser, 'open_work', 3000);
      await page(browser, 'click', 'Tidewater', 'library');
      same(await shown(browser, 'vv-opening-work main'), part, 'the page of a part');
    } finally {
      await app?.close();
      removeSpace(space);
      await renderer.close();
    }
  });
}

/** Where each gap of a screen stands from its corner, with its size, its corners and its grey. Runs in either page. */
const placed = ({ screen, piece = '' }) => {
  const area = document.querySelector(screen);
  const gaps = [...(area?.querySelectorAll(`${piece} .vv-sk`) ?? [])];
  if (!gaps.length) return null;
  const from = area.getBoundingClientRect();
  return gaps.map((gap) => {
    const box = gap.getBoundingClientRect();
    const css = getComputedStyle(gap);
    return { box: [box.x - from.x - area.clientLeft, box.y - from.y - area.clientTop, box.width, box.height].map(Math.round), corner: css.borderTopLeftRadius, colour: css.backgroundColor };
  });
};

/** The same gaps in the same places: a pixel of rounding is allowed, as the columns of a board are a fraction off. */
function inPlace(app, board, what) {
  assert.equal(app.length, board.length, `the gaps of ${what}`);
  app.forEach((gap, at) => {
    const near = gap.box.every((value, side) => Math.abs(value - board[at].box[side]) <= 1);
    assert.deepEqual(near ? { ...gap, box: board[at].box } : gap, board[at], `gap ${at + 1} of ${what}`);
  });
}

/** The Notas list is narrower than the cell of NotasEstados: each pair is read as shares of its line and steps from the first. */
const pairs = (selector) => {
  const gaps = [...document.querySelectorAll(`${selector} .vv-sk`)];
  const first = gaps[0]?.getBoundingClientRect().y;
  return gaps.length ? gaps.map((gap) => {
    const box = gap.getBoundingClientRect();
    return [Math.round((100 * box.width) / gap.parentElement.getBoundingClientRect().width), Math.round(box.height), Math.round(box.y - first)];
  }) : null;
};

const waiting = (browser, read, asked) => eventually(() => browser.execute(read, asked), Boolean, { message: `the gaps of ${JSON.stringify(asked)}`, timeout: 4000 });

/** The screens whose boards draw their own wait, with its panel at the right or its column at the left. */
const OWN = [
  // Of Entregas its panel: the month keeps the five weeks a month takes, where the board draws four.
  { board: 'Entregas', command: 'deliveries', within: 'vv-calendar main', piece: '.vv-side', open: (browser) => openView(browser, 'Calendario') },
  { board: 'Metricas', command: 'work_metrics', within: 'vv-metrics-pane', open: (browser) => openView(browser, 'Métricas') },
  // La escritura is waited for on the way back to it: its tab is pressed once, Métricas left and returned to. The tab is a
  // place of its own for «Atrás», so each way takes two presses.
  { board: 'MetricasOficio', command: 'work_metrics', within: 'vv-metrics-pane', open: async (browser, slowed) => {
    await openView(browser, 'Métricas');
    await click(browser, 'vv-metrics-tabs ki-segment', 'La escritura');
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-metrics-writing h1'))), Boolean, { message: 'La escritura' });
    await page(browser, 'click', 'Atrás', 'titleBar');
    await eventually(() => browser.execute(() => !document.querySelector('vv-metrics-writing')), Boolean, { message: 'back on La historia' });
    await page(browser, 'click', 'Atrás', 'titleBar');
    await eventually(() => browser.execute(() => !document.querySelector('vv-metrics-pane')), Boolean, { message: 'back from Métricas' });
    await slowed();
    await page(browser, 'click', 'Adelante', 'titleBar');
    await page(browser, 'click', 'Adelante', 'titleBar');
  } },
];

for (const appearance of ['light', 'dark']) {
  for (const { board: name, command, within, piece, open } of OWN) {
    test(`E75 · ${name} waits in the shape of its own screen, in ${appearance}`, async () => {
      const renderer = await artboardRenderer();
      const space = metricasSpace();
      let app;
      try {
        const drawing = await drawnIn(renderer, name, appearance === 'dark', { props: { cargando: true } });
        // The wait of MetricasOficio does not say that its column of 236 holds its padding, as the loaded column of the same board does.
        await drawing.evaluate(() => document.querySelectorAll('main[aria-busy] > div').forEach((column) => { column.style.boxSizing = 'border-box'; }));
        const expected = await drawing.evaluate(placed, { screen: 'main[aria-busy="true"]', piece });
        app = await launchApp(space, { appearance });
        const { browser } = app;
        await openWork(browser);
        await sizeViewport(browser, 1440, 900);
        const slowed = () => slow(browser, command, 8000);
        if (name !== 'MetricasOficio') await slowed();
        await open(browser, slowed);
        inPlace(await waiting(browser, placed, { screen: within, piece }), expected, name);
      } finally {
        await app?.close();
        removeSpace(space);
        await renderer.close();
      }
    });
  }

  test(`E75 · the list of Notas waits in the drawn pairs, in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    const space = metricasSpace();
    let app;
    try {
      const drawing = await drawnIn(renderer, 'NotasEstados', appearance === 'dark');
      await drawing.evaluate(() => [...document.querySelectorAll('.gi-cell')].find((cell) => cell.querySelector('h2').textContent.trim() === 'Cargando').setAttribute('data-wait', ''));
      const expected = await drawing.evaluate(pairs, '[data-wait]');
      app = await launchApp(space, { appearance });
      const { browser } = app;
      await openWork(browser);
      await sizeViewport(browser, 1440, 900);
      await slow(browser, 'notebook', 8000);
      await page(browser, 'click', 'Cuaderno', 'navigator');
      await page(browser, 'click', 'Notas', 'navigator');
      assert.deepEqual(await waiting(browser, pairs, 'vv-notes-page .list'), expected);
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
