// gdd:maps-6
import assert from 'node:assert/strict';
import { sizeViewport } from '../support/design-page.mjs';
import { launchApp } from '../support/app.mjs';
import { inMaps, openAroundMap, openChapterMap, tellChapter, write } from '../support/maps.mjs';
import { chooseFromNodeMenu } from '../support/root-actions.mjs';
import { boards, piece } from '../support/same-words.mjs';
import { segmentWords } from '../support/segments.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, openWork, openView, page } from '../support/ui.mjs';

const sized = (appearance, work) => inMaps(async (browser) => {
  await sizeViewport(browser, 1440, 900);
  await work({ browser });
}, { appearance }, (space) => {
  tellChapter(space, 'nora');
  write(space, 'tidewater/roots/characters/theo.md', 'type: Character\ntitle: Theo\nx-vivarium-connections:\n  - with: iris.md\n    labels: [{ value: vecinos }]');
});

/** Picks the line of the map that says `label`, as the drawing has one picked, and waits for its detail. */
const pickLine = (label) => async ({ browser }) => {
  await openAroundMap(browser);
  await chooseFromNodeMenu(browser, 'Nora Vance', 'only');
  await eventually(() => browser.execute(() => document.querySelector('vv-map .vv-node button.centre')?.textContent.trim()), (centre) => centre === 'Nora Vance', { message: 'the map around Nora' });
  await browser.execute((label) => [...document.querySelectorAll('vv-map .vv-edge-label')].find((item) => item.textContent.trim() === label)
    .dispatchEvent(new MouseEvent('click', { bubbles: true })), label);
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map-edge aside'))), Boolean, { message: 'the detail of the picked line' });
};

// What the words of a map do not say: the air of its bar, the paper under all of it, its zoom, and how its lines and its roots are drawn.
const DRAWING = 'main > div:last-child';
const LINE = ['stroke', 'stroke-width', 'stroke-dasharray'];
const MAP = [
  piece('the bar', 'vv-map-controls .toolbar', 'main > div', ['padding', 'column-gap']),
  piece('what follows the picker', 'vv-map-controls .sep', 'main > div > [aria-hidden]', ['after'], ['vv-map-controls :is(.picker, .trigger)', 'main > div > .vv-chip']),
  piece('the second type', 'vv-map-controls .chips .vv-chip + .vv-chip', 'main > div > [aria-pressed] + [aria-pressed]', ['after'],
    ['vv-map-controls .chips .vv-chip', 'main > div > [aria-pressed]']),
  piece('the paper', '.map-page', DRAWING, ['background-image', 'background-size']),
  piece('the paper under the legend', '.foot', `${DRAWING} > p`, ['background-color']),
  piece('the zoom', '.zoom', `${DRAWING} > p + div`, ['padding', 'column-gap', 'border-radius', 'background-color', 'box-shadow']),
  piece('a relationship', 'svg path.look-relation:not(.accent, .chosen)', `${DRAWING} line:not([style*=dash], [style*=moss])`, LINE),
  piece('a link', 'svg path.look-link', `${DRAWING} line[style*="2 4"]`, LINE),
  piece('who is in the middle', '.vv-node .centre', '.pm-node[data-k=me]', ['height', 'padding', 'border', 'box-shadow']),
  piece('another person', '.vv-node .person:not(.centre, .selected)', '.pm-node:not([data-k], [aria-pressed])', ['height', 'padding', 'border']),
  piece('a place or a secret', '.vv-node button:not(.person)', '.pm-node[data-k=far]', ['height', 'padding-left', 'border', 'background-color']),
];
const CHAPTER = [
  piece('a connection with its words', 'svg path.labelled', `${DRAWING} line:not([style*=dash], [style*=moss])`, LINE),
  piece('what she knows', '.vv-node:has(.centre) .vv-knows', '.mc-sabe', ['under', 'border-top-width'], ['.vv-node .centre', '.pm-node']),
  piece('what another one knows', '.vv-node:not(:has(.centre)) .vv-knows', '.pm-node + .mc-sabe ~ .pm-node + .mc-sabe', ['under'],
    ['.vv-node:not(:has(.centre)):has(.vv-knows) button', '.pm-node + .mc-sabe ~ .pm-node']),
  piece('its words', '.vv-knows span', '.mc-sabe span', ['padding', 'border-radius', 'font-size', 'line-height', 'color', 'background-color']),
];

const chapter = async ({ browser }) => {
  await openChapterMap(browser);
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map .vv-knows'))), Boolean, { message: 'who knows what in the chapter' });
  await eventually(() => browser.execute(() => document.querySelectorAll('vv-map-chapter-knows li').length), (count) => count === 3, { message: 'what each one knows, in the panel' });
};

/** In the narrowest window the types and the suggestions have a second row, in every view, and nothing of the bar is cut. */
const narrow = async ({ browser }) => {
  await sizeViewport(browser, 960, 600);
  const bar = () => browser.execute(() => {
    const row = document.querySelector('vv-map-controls .toolbar');
    const shape = (el) => getComputedStyle(el).display;
    const holder = (el) => (shape(el.parentElement) === 'contents' ? holder(el.parentElement) : el.parentElement);
    const cut = [...row.querySelectorAll('*')].filter((el) => el.checkVisibility() && !el.closest('ki-menu') && !['inline', 'contents'].includes(shape(el)))
      .filter((el) => el.scrollWidth > el.clientWidth + 1 || el.getBoundingClientRect().right > holder(el).getBoundingClientRect().right + 1);
    return { view: row.querySelector('.modes .chosen').textContent.trim(), height: row.offsetHeight, cut: cut.map((el) => el.textContent.trim() || el.getAttribute('name') || el.localName) };
  });
  const views = [];
  for (const view of ['Alrededor de', 'Un capítulo', 'Todo']) {
    await page(browser, 'click', view, 'editor');
    views.push(await eventually(bar, (now) => now.view === view, { message: `the view «${view}»` }));
  }
  const { cut, out } = await browser.execute(segmentWords, 'vv-map-controls');
  assert.deepEqual({ cut, out }, { cut: [], out: [] }, 'the words of the views of the map are whole');
  assert.deepEqual(views.flatMap(({ cut }) => cut), [], 'nothing of the bar is cut');
  assert.equal(new Set(views.map(({ height }) => height)).size, 1, `the bar is as tall in the three views: ${views.map(({ height }) => height)}`);
};

boards('maps-6 · the map around a root and the map of a chapter', sized, [
  { go: pickLine('la marea entre ellas'), board: 'Mapa', within: 'main', drawnWithin: 'main', least: 9, ignoring: ['family'], pieces: MAP,
    but: { Lugares: 'no place is drawn around this root, so its chip is off',
      NV: 'the initials of a node are a pseudo-element, which the reading cannot see' } },
  { board: 'Mapa', within: 'vv-map-edge aside', drawnWithin: 'aside[aria-label="Detalle de la línea"]', least: 9, ignoring: ['family'] },
  { go: chapter, board: 'MapaCapitulo', within: 'main', drawnWithin: 'main', least: 8, must: ['vecinos'], ignoring: ['family'], pieces: [...MAP, ...CHAPTER],
    but: { Lugares: 'the chapter names no place here, so its chip is off' } },
  { board: 'MapaCapitulo', within: 'vv-map-chapter-knows aside', drawnWithin: 'aside[aria-label="Qué sabe cada una"]', least: 5, ignoring: ['family'] },
  { board: 'MapaCapitulo', within: 'header .trail', drawnWithin: 'nav[aria-label="Dónde estás"]', least: 1, must: ['Mapa'], ignoring: ['family'] },
  { go: narrow },
]);

const rootless = async (appearance, run) => {
  const space = makeSpace();
  let app;
  try {
    app = await launchApp(space, { appearance });
    await openWork(app.browser);
    await run({ browser: app.browser });
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
};

/** A view with nothing to draw, on its own icon, with what there is to do set by the same spaces. */
const empty = (view, name, cell, icon, more = []) => ({
  go: ({ browser }) => openView(browser, name),
  board: 'EstadosRaiz', cell, within: `${view} ki-empty-state`, drawnWithin: '[data-chosen] .st-frame', least: 2,
  pieces: [piece('its icon', `${view} ki-empty-state > ki-icon[name=${icon}]`, `[data-chosen] ki-icon[name=${icon}]`, ['width', 'height', 'color']), ...more],
});

// EstadosRaiz draws a work without roots as a composed empty state, in the map and in the metrics.
boards('maps-6 · a work without roots', rootless, [
  {
    ...empty('vv-map', 'Mapa', 'P12 · Árbol sin raíces', 'waypoints', [
      piece('its button', 'vv-map ki-empty-state > ki-button', '[data-chosen] ki-button', ['.variant', '.size', 'under', 'left'], ['vv-map ki-empty-state > ki-icon', '[data-chosen] ki-icon']),
    ]),
    must: ['El mapa está vacío', 'Las raíces aparecen aquí al crearlas a mano o al aceptar las que propone la IA.'],
  },
  empty('vv-metrics-story', 'Métricas', 'P13 · Métricas sin datos', 'chart-column'),
  { go: async ({ browser }) => assert.equal(await browser.execute(() => document.querySelectorAll('vv-metrics-story :is(vv-metrics-grid, vv-metrics-side)').length), 0, 'no empty grid under it') },
]);
