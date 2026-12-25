// gdd:outline-view-design-1 — The Escaleta's Recorrido says what it shares with "DocEscaleta.dc.html" as that board draws it, light
// and dark: the head with how much is published, the card with its legend and threads, the stations, the rows under them and the
// open station's parts.
// gdd:outline-view-design-2 — The Escaleta's Tablero says what it shares with "DocEscaletaTablero.dc.html" as that board draws it:
// its bar, its columns, their captions, their cards and «Añadir parte».
//
// gdd:outline-view-design-3 — What is opened on the Escaleta says what it shares with its cell of "EscaletaEstados.dc.html" as that
// cell draws it: who narrates, a new thread, the card of an episode, and a work with no outline yet.
//
// Each test renders the board in WebKit at 1440×900, opens the fixture's Escaleta in the app (fixture "outline-views", invented
// text; four episodes where the boards draw nine) and compares how the words both say are drawn.
import { readdirSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { chooseWork, commitAt, launchAt } from '../support/resume.mjs';
import { NOW, OUTLINE, WORK, inOutline, openOutline, serialSpace } from '../support/outline-views.mjs';
import { boards } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

/** The fixture's work with no episodes and an empty outline, committed. */
function newWork() {
  const space = serialSpace();
  const branches = path.join(space, WORK, 'branches');
  for (const entry of readdirSync(branches)) rmSync(path.join(branches, entry), { recursive: true });
  writeFileSync(path.join(space, OUTLINE), '---\ntype: Outline\n---\n');
  commitAt(space, 'Sin episodios', new Date(2026, 11, 18, 21, 0, 0));
  return space;
}

const inSpace = (make) => async (appearance, run) => {
  const space = make();
  const app = await launchAt(space, NOW, { appearance });
  try {
    await run({ browser: app.browser, space, app });
  } finally {
    try {
      await app.close();
    } finally {
      removeSpace(space);
    }
  }
};
const withApp = inSpace(serialSpace);

const press = (browser, selector) => eventually(() => browser.execute('const el = document.querySelector(arguments[0]); el?.click(); return Boolean(el)', selector), Boolean, { message: `press ${selector}` });

const openBoard = async ({ browser }) => {
  await browser.execute("[...document.querySelectorAll('vv-view-toggle button')].find((el) => el.textContent.trim() === 'Tablero').click()");
  await eventually(() => inOutline(browser, 'board'), (view) => view !== null && view.columns.length === 4, { message: 'the Tablero' });
};

// The thread tones follow who narrates first: Iris in the boards, Nora in the fixture.
const TONES = { Iris: 'the fixture gives her the second thread tone', Nora: 'the fixture gives her the first thread tone' };
const unwritten = 'unwritten in the fixture, so drawn on the paper (DocEscaleta, data-st="no")';

boards('outline-view-design-1 · the Recorrido', withApp, [
  { go: ({ browser }) => openOutline(browser), board: 'DocEscaleta', within: 'vv-doc-outline-view, vv-view-toggle', drawnWithin: 'main, .vv-seg', least: 29,
    but: { ...TONES, 'Víspera': unwritten } },
]);

boards('outline-view-design-2 · the Tablero', withApp, [
  { go: async (context) => { await openOutline(context.browser); await openBoard(context); }, board: 'DocEscaletaTablero', within: 'vv-doc-outline-view, vv-view-toggle', drawnWithin: 'main, .vv-seg', least: 13,
    but: { '6 (I) · Nora': unwritten, '7 (I) · Iris': unwritten } },
]);

boards('outline-view-design-3 · what opens on the Recorrido', withApp, [
  {
    go: async ({ browser }) => {
      await openOutline(browser);
      await press(browser, '.de-part .de-who[data-h="1"]');
    },
    board: 'EscaletaEstados', cell: 'Cambiar quién narra', within: 'vv-outline-narrator ki-menu', least: 2,
  },
  { go: ({ browser }) => press(browser, '.de-new-thread'), board: 'EscaletaEstados', cell: 'Un hilo nuevo', within: '.de-thread', least: 3 },
  { go: ({ browser }) => press(browser, '.de-edit-station'), board: 'EscaletaEstados', cell: 'Editar un episodio', within: '.de-station', least: 3 },
]);

boards('outline-view-design-3 · a work with no outline', inSpace(newWork), [
  {
    go: async ({ browser }) => {
      await chooseWork(browser);
      await page(browser, 'click', 'Escaleta', 'navigator');
      await eventually(() => browser.execute("return Boolean(document.querySelector('.de-empty-work'))"), Boolean, { message: 'the empty state' });
    },
    board: 'EscaletaEstados', cell: 'Obra nueva', within: '.de-empty-work', least: 4,
  },
]);
