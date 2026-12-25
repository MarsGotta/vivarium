// gdd:insert-1 — The menu that inserts a block and the menu of a block's handle read as Insertar, InsertarEstados and the
// catalogue of InsertarCatalogo draw them, in light and dark.
import assert from 'node:assert/strict';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { hoverBlock, openMenu } from '../support/blocks.mjs';
import { offered, typeKeys } from '../support/insert.mjs';
import { boards } from '../support/same-words.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const MENU = '.slash-menu';

const part = async (appearance, work) => {
  const space = makeSpace();
  let app;
  try {
    app = await launchApp(space, { appearance });
    await openPart(app.browser);
    await work({ app, browser: app.browser });
  } finally {
    await app?.close();
    removeSpace(space);
  }
};

/** A new line at the end of the part with these keys typed in it. */
async function slash(browser, words) {
  await page(browser, 'caret', -1, 'end');
  await sleep(120);
  await browser.keys('Enter');
  await typeKeys(browser, words);
  await eventually(() => offered(browser), (rows) => rows.length > 0 || words.length > 3, { message: `the menu at ${words}` });
}

/** Takes the menu and what was typed away. */
async function clear(browser, words) {
  await browser.keys('Escape');
  for (let index = 0; index <= words.length; index += 1) await browser.execute(() => document.execCommand('delete'));
}

boards('E66, E67 · the menu that inserts a block', part, [
  { go: async ({ browser }) => {
    await slash(browser, '/');
    // InsertarCatalogo names every block; each has its row in a part.
    const renderer = await artboardRenderer();
    try {
      const catalogue = (await renderer.render('InsertarCatalogo', { height: 2000 })).page;
      const names = await catalogue.evaluate(() => [...document.querySelectorAll('.ct-n')].map((name) => name.textContent.trim()));
      const rows = (await offered(browser)).map((row) => row.replace(' (off)', ''));
      assert.ok(names.length >= 37, `the catalogue reads: ${names.length}`);
      // «Separador» is drawn and the menu does not offer it: a difference left to the owner, not built here.
      assert.deepEqual(names.filter((name) => !rows.includes(name)), ['Separador']);
    } finally {
      await renderer.close();
    }
  }, board: 'Insertar', within: MENU, drawnWithin: '.vv-ins', least: 8 },
  { go: async ({ browser }) => {
    await clear(browser, '/');
    await slash(browser, '/graf');
  }, board: 'InsertarEstados', cell: 'Buscar', within: MENU, drawnWithin: '[data-chosen] [role="listbox"]', least: 3 },
  { go: async ({ browser }) => {
    await clear(browser, '/graf');
    await slash(browser, '/bicicleta');
  }, board: 'InsertarEstados', cell: 'No hay ningún bloque así', within: MENU, drawnWithin: '[data-chosen] [role="listbox"]', least: 4 },
  { go: async ({ browser }) => {
    await clear(browser, '/bicicleta');
    await slash(browser, '/vista');
    await browser.keys('Enter');
  }, board: 'InsertarEstados', cell: 'Vista de raíces: qué y en qué forma', within: MENU, drawnWithin: '[data-chosen] .vv-menu', least: 6 },
  { go: async ({ browser }) => {
    await browser.keys('Escape');
    await clear(browser, '/vista');
    await hoverBlock(browser, 1);
    await openMenu(browser);
  }, board: 'InsertarEstados', cell: 'El asa de un bloque', within: 'ki-menu[open]', drawnWithin: '[data-chosen] [role="menu"]', least: 6,
    but: { 'Añadir a una raíz…': 'the cell draws this row hovered' } },
  { go: async ({ browser }) => {
    await browser.execute(() => document.querySelector('ki-menu[open] ki-menu-item[value="turn"], ki-menu[open] ki-menu-item').shadowRoot.querySelector('[part="item"]').click());
    await eventually(() => browser.execute(() => [...document.querySelectorAll('ki-menu[open] ki-menu-item')].map((item) => item.textContent.trim())),
      (rows) => rows.includes('Título 2'), { message: 'the kinds a block turns into' });
  }, board: 'InsertarEstados', cell: 'Convertir en', within: 'ki-menu[open]', drawnWithin: '[data-chosen] [role="menu"]', least: 6,
    but: { 'Título 2': 'the cell draws this row hovered', '##': 'on the hovered row' } },
]);
