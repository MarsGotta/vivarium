// gdd:metrics-6 — Métricas says what it shares with "Metricas.dc.html" («La historia») and "MetricasOficio.dc.html" («La escritura»)
// as those boards draw it, and its states what they share with their cells of "MetricasEstados.dc.html", light and dark. Salud's
// popover does the same with its cell of "EstadosMarco.dc.html".
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { sizeViewport } from '../support/design-page.mjs';
import { CHAPTER, click, metricasSpace, writePart } from '../support/metricas.mjs';
import { write } from '../support/maps.mjs';
import { launchApp } from '../support/app.mjs';
import { metricsFixture, openHealth } from '../support/metrics.mjs';
import { boards } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { press } from '../support/views.mjs';
import { eventually, openView, openWork } from '../support/ui.mjs';

const inSpace = (options = {}, seed = () => {}) => async (appearance, run) => {
  const space = metricasSpace(options);
  seed(space);
  let app;
  try {
    app = await launchApp(space, { appearance });
    await sizeViewport(app.browser, 1440, 900);
    await openWork(app.browser);
    await openView(app.browser, 'Métricas');
    await eventually(() => app.browser.execute(() => Boolean(document.querySelector('vv-metrics-pane h1'))), Boolean, { message: 'Métricas counted' });
    await run({ browser: app.browser, space, app });
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
};

const SIDE = 'vv-metrics-pane .vv-side';
const says = (browser, words) => eventually(() => browser.execute(() => document.querySelector('vv-metrics-pane')?.innerText ?? ''), (text) => text.includes(words), { message: words });
const writing = async ({ browser }) => {
  await click(browser, '.vv-seg button', 'La escritura');
  await says(browser, '¿Cuánto se habla?');
};
/** On «La escritura», the part at `index` of the whole list, last written first. */
const part = async (browser, index) => {
  await click(browser, 'vv-metrics-parts .all', null).catch(() => {});
  await eventually(() => browser.execute(() => document.querySelectorAll('vv-metrics-parts .part').length), (count) => count === 7, { message: 'every written part' });
  await browser.execute((at) => document.querySelectorAll('vv-metrics-parts .part')[at].click(), index);
};

boards('metrics-6 · Métricas', inSpace(), [
  { board: 'Metricas', within: 'vv-metrics-pane', drawnWithin: 'main, aside', least: 3 },
  {
    go: async ({ browser }) => {
      await press(browser, 'vv-metrics-grid .name', 'Ada');
      await click(browser, `${SIDE} ki-button`, 'Decidir dónde vuelve');
      await says(browser, '¿Dónde vuelve Ada?');
    },
    board: 'MetricasEstados', cell: 'Decidir dónde vuelve', within: SIDE, least: 2,
  },
  {
    go: async ({ browser }) => {
      await click(browser, 'vv-metrics-asked ki-button', 'Está bien así');
      await says(browser, '1 apartada');
    },
    // The cell's own title says the button's words.
    board: 'MetricasEstados', cell: 'Está bien así', within: 'vv-metrics-asked, ki-toast', drawnWithout: '.gi-cell > :first-child', least: 2,
  },
  { go: writing, board: 'MetricasOficio', within: 'vv-metrics-pane', drawnWithin: 'main, aside', least: 3 },
  {
    go: async ({ browser }) => {
      await part(browser, 4);
      await says(browser, 'miden casi lo mismo');
    },
    board: 'MetricasEstados', cell: 'Un tramo que suena igual', within: 'vv-metrics-writing', least: 1,
    but: { 'Ir al párrafo': 'secondary, as the full screen MetricasOficio draws it; a screen wins over a cell' },
  },
  {
    go: async ({ browser }) => {
      await part(browser, 3);
      await says(browser, '«barcas» · 3');
      await click(browser, 'vv-metrics-writing .vv-chip', '«barcas» · 3');
      await says(browser, 'No contar esta palabra');
    },
    board: 'MetricasEstados', cell: 'Dónde cae una palabra', within: 'vv-metrics-writing', least: 1,
  },
]);

boards('metrics-6 · few parts', inSpace({ parts: 2 }), [
  { board: 'MetricasEstados', cell: 'Pocas partes todavía', within: 'vv-metrics-pane', least: 1 },
]);

boards('metrics-6 · no parts', inSpace({ parts: 0 }), [
  { board: 'MetricasEstados', cell: 'Aún no hay partes', within: 'vv-metrics-pane', least: 1 },
]);

const shared = (space) => {
  write(space, 'tidewater/roots/characters/clara-vidal.md', 'type: Character\ntitle: Clara Vidal\nx-vivarium-alias: [Clara]');
  write(space, 'tidewater/roots/characters/clara-soto.md', 'type: Character\ntitle: Clara Soto\nx-vivarium-alias: [Clara]');
  writePart(space, 6, 'Clara no llegó. Nora preguntó por Clara.');
  writeFileSync(path.join(space, CHAPTER, 'part-10.md'), Buffer.from([0x2d, 0x2d, 0x2d, 0x0a, 0xff, 0xfe, 0x0a]));
};

boards('metrics-6 · a shared name and a part that cannot be read', inSpace({}, shared), [
  { board: 'MetricasEstados', cell: 'Dos raíces con el mismo nombre', within: 'vv-metrics-pane', least: 1 },
  { board: 'MetricasEstados', cell: 'No se ha podido contar', within: 'vv-metrics-pane', least: 1 },
]);

const withProblems = async (appearance, run) => {
  const ends = [];
  try {
    // The popover opens only when something asks to be put right, so the space carries a few real problems.
    const { browser, space } = await metricsFixture({ after: (end) => ends.push(end) }, { appearance, problems: true });
    await sizeViewport(browser, 1440, 900);
    await run({ browser, space });
  } finally {
    for (const end of ends) await end();
  }
};

boards('metrics-6 · Salud', withProblems, [
  { go: ({ browser }) => openHealth(browser), board: 'EstadosMarco', cell: 'Salud se abre hacia arriba y en lenguaje llano', within: 'footer [role=region]', least: 2 },
]);
