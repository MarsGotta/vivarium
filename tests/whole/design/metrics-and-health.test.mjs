// gdd:metrics-6 — Métricas says what it shares with "Metricas.dc.html" («La historia») and "MetricasOficio.dc.html" («La escritura»)
// as those boards draw it, and its states what they share with their cells of "MetricasEstados.dc.html", light and dark: the words both
// have, and the lines, the spaces and the places the words do not tell. Salud does the same with "PropEstado.dc.html" and, open, with its
// cell of "EstadosMarco.dc.html".
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { sizeViewport } from '../support/design-page.mjs';
import { CHAPTER, click, metricasSpace, writePart } from '../support/metricas.mjs';
import { write } from '../support/maps.mjs';
import { launchApp } from '../support/app.mjs';
import { metricsFixture, openHealth } from '../support/metrics.mjs';
import { boards, piece } from '../support/same-words.mjs';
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

// What the words do not tell of «La historia»: its lines and spaces, and how what depends on the work is set.
const DETAIL = 'main aside';
const DATA = [`${SIDE} dl`, `${DETAIL} > div:nth-of-type(2)`];
const HELP = [
  piece('the tabs', 'vv-metrics-tabs .vv-seg', 'main .vv-seg', ['width']),
  piece('how to read it', `${SIDE} > div`, `${DETAIL} > div`, ['padding-top', 'border-top', 'row-gap']),
  piece('what it is for', `${SIDE} > div + div`, `${DETAIL} > div + div`, ['padding-top', 'border-top']),
];
const SAID = piece('the sentence', `${SIDE} > p`, `${DETAIL} > p`, ['font-family', 'font-size', 'line-height', 'color']);
const FACTS = [
  piece('the data', ...DATA, ['padding-top', 'border-top']),
  piece('the second of the data', `${SIDE} dt:nth-of-type(2)`, `${DETAIL} > div:nth-of-type(2) > div:nth-child(2) > span`, ['top'], DATA),
  piece('a value', `${SIDE} dd`, `${DETAIL} > div:nth-of-type(2) span + span`, ['left'], DATA),
  piece('the buttons', `${SIDE} .actions`, `${DETAIL} > div:nth-of-type(3)`, ['under', 'row-gap'], DATA),
];
const CELL = '[data-chosen] .gi-f';
const SENTENCES = [
  piece('a sentence', `${SIDE} li`, `${CELL} a`, ['padding-top', 'padding-bottom', 'border-top']),
  piece('the next one', `${SIDE} li + li`, `${CELL} a + a`, ['under'], [`${SIDE} li`, `${CELL} a`]),
  piece('its place', `${SIDE} li .vv-meta`, `${CELL} a .vv-meta`, ['line-height']),
];
const FEW = [piece('the note', '.few', `${CELL} > p`, ['margin-top', 'font-size', 'line-height', 'color'])];
const NOTHING = [
  piece('the block', '.nothing', `${CELL} > div`, ['align-items', 'max-width', 'row-gap']),
  piece('its icon', '.nothing ki-icon', `${CELL} ki-icon`, ['width', 'height', 'color']),
  piece('its title', '.nothing h1', `${CELL} b`, ['under', 'left', 'line-height'], ['.nothing ki-icon', `${CELL} ki-icon`]),
  piece('its button', '.nothing ki-button', `${CELL} ki-button`, ['under', 'left'], ['.nothing p', `${CELL} span`]),
];

// And of «La escritura».
const PAGE = 'vv-metrics-writing main';
const COLUMNS = 'main > div > div:nth-of-type(2)';
const LIST = [
  piece('the heading of the list', 'vv-metrics-parts .head', 'main > nav > p', ['margin', 'padding']),
  piece('a part', 'vv-metrics-parts .part', 'main > nav > button', ['padding', 'border-radius', 'row-gap', 'column-gap', 'line-height']),
  piece('its small bars', 'vv-metrics-parts .small i', 'main > nav i', ['max-width']),
  piece('the way to every part', 'vv-metrics-parts .all', 'main > nav > ki-button', ['.variant', '.size', 'left', 'under'],
    ['vv-metrics-parts .part:nth-last-child(2)', 'main > nav > button:nth-last-of-type(1)']),
];
const PAGES = [
  piece('the tabs', 'vv-metrics-tabs .vv-seg', 'main .vv-seg', ['top', 'width'], [`${PAGE} h1`, 'main h1']),
  piece('the pace', `${PAGE} section`, 'main section', ['margin-top']),
  piece('what it is', `${PAGE} section .explain`, 'main section .mo-x', ['under'], [`${PAGE} h2`, 'main h2']),
  piece('a bar', `${PAGE} .bar`, 'main .mo-b', ['height']),
  piece('the note', `${PAGE} .note`, 'main .mo-n', ['padding', 'column-gap', 'margin-top']),
  piece('the talk', `${PAGE} .columns h2`, `${COLUMNS} h2`, ['under'], [`${PAGE} .note`, 'main .mo-n']),
  piece('its strip', `${PAGE} .talk`, `${COLUMNS} [role=img]`, ['margin-top']),
  piece('a paragraph of the strip', `${PAGE} .talk i`, `${COLUMNS} .mo-d`, ['max-width', 'height']),
  piece('what it adds up to', `${PAGE} .talk + p`, `${COLUMNS} [role=img] + p`, ['margin-top', 'font-size', 'line-height', 'color']),
];
const WORD = [
  piece('the words', `${PAGE} .chips`, `${COLUMNS} > section + section > div`, ['margin-top', 'column-gap']),
  piece('a word', `${PAGE} .chips .vv-chip`, `${COLUMNS} .vv-chip`, ['min-height']),
  piece('the dot under a paragraph that has it', `${PAGE} .bar.falls::after`, 'main .mo-b[data-m]::after', ['background-color', 'width', 'height', 'bottom']),
  piece('what to do with it', `${PAGE} .actions`, `${COLUMNS} > section + section > div + div`, ['margin', 'column-gap']),
];
const NO_WORDS = [
  piece('the words', `${PAGE} .chips > :first-child`, `${COLUMNS} > section + section > div + p`, ['margin', 'font-size', 'color', 'under'],
    [`${PAGE} .columns section + section .explain`, `${COLUMNS} > section + section > p`]),
];

const says = (browser, words) => eventually(() => browser.execute(() => document.querySelector('vv-metrics-pane')?.innerText ?? ''), (text) => text.includes(words), { message: words });
const writing = async ({ browser }) => {
  await click(browser, '.vv-seg ki-segment', 'La escritura');
  await says(browser, '¿Cuánto se habla?');
};
/** On «La escritura», the part at `index` of the whole list, last written first. */
const part = async (browser, index) => {
  await click(browser, 'vv-metrics-parts .all', null).catch(() => {});
  await eventually(() => browser.execute(() => document.querySelectorAll('vv-metrics-parts .part').length), (count) => count === 7, { message: 'every written part' });
  await browser.execute((at) => document.querySelectorAll('vv-metrics-parts .part')[at].click(), index);
};

boards('metrics-6 · Métricas', inSpace(), [
  { board: 'Metricas', within: 'vv-metrics-pane', drawnWithin: 'main, aside', least: 3, pieces: HELP },
  {
    go: async ({ browser }) => {
      await press(browser, 'vv-metrics-grid [role=gridcell]', 'Nora sale 3 veces');
      await says(browser, 'Es la primera vez');
    },
    board: 'Metricas', state: { sel: { r: 0, c: 1 } }, within: SIDE, drawnWithin: DETAIL, least: 5, must: ['Publicada'], pieces: FACTS,
  },
  {
    go: async ({ browser }) => {
      await browser.execute((side) => [...document.querySelectorAll(`${side} ki-button`)].find((item) => item.textContent.includes('Leer las frases')).click(), SIDE);
      await says(browser, 'Sale 3 veces');
    },
    board: 'MetricasEstados', cell: 'Las frases donde sale', within: SIDE, least: 1, pieces: SENTENCES,
  },
  {
    go: async ({ browser }) => {
      await press(browser, 'vv-metrics-grid [role=columnheader]', null);
      await says(browser, 'Ver en la Escaleta');
    },
    board: 'Metricas', state: { sel: { c: 1 } }, within: SIDE, drawnWithin: DETAIL, least: 4, must: ['Publicada'], pieces: FACTS,
  },
  {
    go: async ({ browser }) => {
      await press(browser, 'vv-metrics-grid .name', 'Ada');
      await says(browser, 'Su recorrido');
    },
    board: 'Metricas', state: { sel: { r: 5 } }, within: SIDE, drawnWithin: DETAIL, least: 5, pieces: [SAID, ...FACTS],
  },
  {
    go: async ({ browser }) => {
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
  { go: writing, board: 'MetricasOficio', within: 'vv-metrics-pane', drawnWithin: 'main, aside', least: 3, pieces: [...LIST, ...PAGES] },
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
  { board: 'MetricasOficio', state: { i: 1, w: 0 }, within: PAGE, drawnWithin: 'main > div', least: 3, pieces: WORD },
  {
    go: async ({ browser }) => {
      await part(browser, 2);
      await says(browser, 'Nada que llame la atención.');
    },
    board: 'MetricasOficio', state: { i: 4 }, within: PAGE, drawnWithin: 'main > div', least: 3, must: ['Nada que llame la atención.'], pieces: NO_WORDS,
  },
]);

boards('metrics-6 · few parts', inSpace({ parts: 2 }), [
  { board: 'MetricasEstados', cell: 'Pocas partes todavía', within: 'vv-metrics-pane', least: 1, pieces: FEW },
]);

boards('metrics-6 · no parts', inSpace({ parts: 0 }), [
  { board: 'MetricasEstados', cell: 'Aún no hay partes', within: 'vv-metrics-pane', least: 1,
    must: ['Aquí verás quién sale y cuándo', 'Aparece solo en cuanto escribas la primera parte. No hay que rellenar nada.'], pieces: NOTHING },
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
  { board: 'PropEstado', props: { salud: 'aviso' }, within: 'footer vv-project-health', least: 1 },
  { go: ({ browser }) => openHealth(browser), board: 'EstadosMarco', cell: 'Salud se abre hacia arriba y en lenguaje llano', within: 'footer [role=region]', least: 2 },
]);
