// gdd:text-menu-1, text-menu-2, text-menu-4, text-menu-5, text-menu-6, text-menu-8, text-menu-10 — The menu of the right button
// over a text reads as ClicDerecho draws it over the page and as each cell of ClicDerechoEstados draws it, in light and dark.
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { languageApp, languageSpace, openPart } from '../support/language.mjs';
import { marks } from '../support/mentions.mjs';
import { openerEnv } from '../support/opener.mjs';
import { emptyClipboard, saveClipboard, seedClipboard } from '../support/pasteboard.mjs';
import { boards } from '../support/same-words.mjs';
import { waitForMarks } from '../support/spelling.mjs';
import { choose, DICTIONARY, menuOn, press, waitForCard, waitForNoMenu } from '../support/text-menu.mjs';
import { eventually, openBranch, page } from '../support/ui.mjs';

const BODY = 'Detrás, el farol seguía encendido.\n\nNora cerró la ventana con una alegria que no.\n';
const KNOWN = 'Detrás el farol seguía encendido cerró la ventana con una que no alegría';
const MENU = '[data-text-menu] > *';
const DRAWN = '[data-chosen] .vv-pop';
/** The cells give a dimmed row the third ink and then dim it again; the app dims the first ink only, so it can still be read. */
const DIMMED = 'the app dims the text colour once, on purpose (text-menu.css), so a dimmed row can still be read';

const withText = async (appearance, work) => {
  const restore = await saveClipboard();
  const after = [];
  const t = { after: (hook) => after.push(hook) };
  try {
    seedClipboard('lo copiado');
    const logs = mkdtempSync(path.join(tmpdir(), 'vivarium-menu-'));
    t.after(() => rmSync(logs, { recursive: true, force: true }));
    const space = languageSpace(t, BODY);
    const app = await languageApp(t, space, { appearance, env: { VIVARIUM_DEBUG_SPELLING: KNOWN, VIVARIUM_DEBUG_DICTIONARY: DICTIONARY, ...openerEnv(logs) } });
    await openPart(app.browser, 'Detrás');
    await waitForMarks(app.browser, ['alegria']);
    await work({ app, browser: app.browser });
  } finally {
    for (const hook of after.reverse()) await hook();
    await restore();
  }
};

const close = async (browser) => {
  await press(browser, { key: 'Escape' });
  await waitForNoMenu(browser);
};
const select = (browser, from) => page(browser, 'selectBetween', from, 0, from, from.length);

boards('E81 · the menu of the text', withText, [
  { go: async ({ browser }) => {
    await select(browser, 'farol');
    await menuOn(browser, 'farol');
  }, board: 'ClicDerecho', within: MENU, drawnWithin: '[role="menu"]', least: 8 },
  { go: async ({ browser }) => {
    await close(browser);
    await page(browser, 'selectBetween', 'farol', 0, 'farol', 0);
    await menuOn(browser, 'farol');
  }, board: 'ClicDerechoEstados', cell: 'Sin nada seleccionado', within: MENU, drawnWithin: DRAWN, least: 8, but: { Cortar: DIMMED, Copiar: DIMMED } },
  { go: async ({ browser }) => {
    await close(browser);
    await select(browser, 'el farol seguía');
    await menuOn(browser, 'farol');
  }, board: 'ClicDerechoEstados', cell: 'Con una frase seleccionada', within: MENU, drawnWithin: DRAWN, least: 8, but: { Consultar: DIMMED } },
  { go: async ({ browser }) => {
    await close(browser);
    await menuOn(browser, 'alegria');
  }, board: 'ClicDerechoEstados', cell: 'Sobre una falta', within: MENU, drawnWithin: DRAWN, least: 10, but: { Cortar: DIMMED, Copiar: DIMMED } },
  { go: async ({ browser }) => {
    await close(browser);
    await eventually(() => marks(browser), (items) => items.includes('Nora'));
    await menuOn(browser, 'Nora');
  }, board: 'ClicDerechoEstados', cell: 'Sobre una raíz', within: MENU, drawnWithin: DRAWN, least: 7, but: { Cortar: DIMMED, Copiar: DIMMED } },
  { go: async ({ browser }) => {
    await close(browser);
    await select(browser, 'farol');
    await menuOn(browser, 'farol');
    await choose(browser, 'Consultar');
    await waitForCard(browser);
  }, board: 'ClicDerechoEstados', cell: 'Consultar', within: MENU, drawnWithin: DRAWN, least: 3 },
  { go: async ({ browser }) => {
    await close(browser);
    await select(browser, 'ventana');
    await menuOn(browser, 'ventana');
    await choose(browser, 'Consultar');
    await waitForCard(browser);
  }, board: 'ClicDerechoEstados', cell: 'Una palabra que no está', within: MENU, drawnWithin: DRAWN, least: 2 },
  { go: async ({ browser }) => {
    await close(browser);
    emptyClipboard();
    await select(browser, 'farol');
    await menuOn(browser, 'farol');
  }, board: 'ClicDerechoEstados', cell: 'Nada que pegar', within: MENU, drawnWithin: DRAWN, least: 7, but: { Pegar: DIMMED } },
  { go: async ({ browser }) => {
    await close(browser);
    seedClipboard('lo copiado');
    await openBranch(browser, 'Parte (I)');
    const word = await eventually(() => browser.execute(() => document.querySelector('.tiptap[contenteditable="false"] p')?.textContent.match(/\p{L}{5,}/u)?.[0]), Boolean);
    await select(browser, word);
    await menuOn(browser, word);
  }, board: 'ClicDerechoEstados', cell: 'En una parte publicada', within: MENU, drawnWithin: DRAWN, least: 5, but: { Cortar: DIMMED, Pegar: DIMMED } },
  { go: async ({ browser }) => {
    await close(browser);
    await openBranch(browser, 'Parte (II)');
    await eventually(() => page(browser, 'shownText', 'editor'), (text) => text.includes('Detrás'));
    await menuOn(browser, 'farol');
    await choose(browser, 'Desactivar la ortografía');
    await select(browser, 'farol');
    emptyClipboard();
    await menuOn(browser, 'farol');
  }, board: 'ClicDerechoEstados', cell: 'Ortografía desactivada', within: MENU, drawnWithin: DRAWN, least: 6, but: { Cortar: DIMMED, Copiar: DIMMED } },
]);
