// gdd:E68 E69 E70 — «Añadir a una raíz» is drawn as its boards draw it (AnadirRaizElegir, AnadirRaizGuardar, AnadirRaizNueva,
// AnadirRaizHecho and the cells of AnadirRaizEstados), light and dark, by the words both say. What it writes is checked in the
// journeys.
import { card, gone, openCard, openPart, pressIn, search, shows } from '../support/add-to-root.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { choose } from '../support/notebook.mjs';
import { inRoots, openRoot } from '../support/roots.mjs';
import { boards } from '../support/same-words.mjs';
import { eventually, page, selectWordSteady } from '../support/ui.mjs';

const SENTENCE = 'Nora contaba las barcas amarradas';

const inDraft = (appearance, work) => inRoots(async (browser) => {
  await sizeViewport(browser, 1440, 900);
  await openPart(browser, 'Parte (II)');
  await work({ browser });
}, { appearance });

const close = async (browser) => {
  await browser.execute(() => document.querySelector('vv-root-card ki-icon-button.close')?.shadowRoot.querySelector('button').click());
  await gone(browser);
};

const first = async ({ browser }) => {
  await openCard(browser, 0, SENTENCE);
  await shows(browser, 'Cerca de esta frase');
};

const keep = async ({ browser }) => {
  await browser.keys(['Enter']);
  await shows(browser, 'Dato de la ficha');
};

const conflict = async ({ browser }) => {
  await close(browser);
  await openCard(browser, 0, SENTENCE);
  await search(browser, 'Nora Vance');
  await browser.keys(['Enter']);
  await shows(browser, 'Qué se guarda');
  await choose(browser, 'Campo', 'x-vivarium-role');
  await pressIn(browser, 'Añadir');
  await shows(browser, 'ya tiene un valor');
};

const unknown = async ({ browser }) => {
  await close(browser);
  await openCard(browser, 0, 'chaquetón');
  await search(browser, 'El abrigo');
  await shows(browser, 'No hay ninguna raíz con ese nombre.');
};

const fresh = async ({ browser }) => {
  await browser.keys(['Enter']);
  await shows(browser, 'Raíz nueva');
};

const done = async ({ browser }) => {
  await pressIn(browser, 'Objeto');
  await pressIn(browser, 'Crear raíz');
  await gone(browser);
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-add-to-root vv-toast ki-toast'))), Boolean, { message: 'the notice' });
};

const LIT = 'the lit row is the first one offered: the drawing\'s is another root';
const KIND = 'the kind lit is the one chosen: nothing is chosen yet, where the drawing chose «Objeto»';

const offer = async ({ browser }) => {
  await selectWordSteady(browser, 0, SENTENCE);
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-selection-bar .bar')?.checkVisibility())), Boolean, { message: 'the bar over the selection' });
};

const pick = async (browser, words, name) => {
  await close(browser);
  await openCard(browser, 0, words);
  await search(browser, name);
  await browser.keys(['Enter']);
};

const alias = async ({ browser }) => {
  await pick(browser, 'quien cuenta deudas', 'Nora Vance');
  await shows(browser, 'Otro nombre suyo.');
};

const secret = async ({ browser }) => {
  await pick(browser, 'Iris caminaba delante, con las manos hundidas', 'cartas');
  await shows(browser, 'Alguien se entera aquí');
};

const published = async ({ browser }) => {
  await close(browser);
  await openPart(browser, 'Parte (I)');
  await openCard(browser, 1, 'Nora la esperaba en la cocina');
  await search(browser, 'Nora Vance');
  await browser.keys(['Enter']);
  await shows(browser, 'publicada');
};

const saved = async ({ browser }) => {
  await pressIn(browser, 'Añadir');
  await gone(browser);
  await openCard(browser, 1, 'Nora la esperaba en la cocina');
  await shows(browser, 'Esta frase ya está en');
};

const PLACE = 'the drawing is a place with its people as links in its fields; this page is a person\'s, laid out as Raiz';

/** The root's page afterwards, with what was kept in it (AnadirRaizFicha). */
const sheet = async ({ browser }) => {
  await close(browser);
  await page(browser, 'click', 'Raíces', 'navigator');
  await openRoot(browser, 'Nora Vance');
  await eventually(() => browser.execute(() => document.querySelector('main h1')?.textContent ?? ''), (name) => name.includes('Nora'), { message: 'the page of the root' });
};

const CARD = { within: 'vv-root-card .vv-ar', drawnWithin: '[role="dialog"]' };
const cell = (title) => ({ board: 'AnadirRaizEstados', cell: title, within: 'vv-root-card .vv-ar' });

boards('E68 · «Añadir a una raíz», step by step', inDraft, [
  { go: offer, board: 'AnadirRaiz', within: 'vv-selection-bar .bar', drawnWithin: '[aria-label="Acciones sobre la selección"]', least: 3 },
  { go: first, board: 'AnadirRaizElegir', ...CARD, least: 6, but: { 'Nora Vance': LIT, Personaje: LIT } },
  { go: keep, board: 'AnadirRaizGuardar', ...CARD, least: 8 },
  { go: conflict, ...cell('La ficha dice otra cosa'), least: 7 },
  { go: unknown, ...cell('Ese nombre aún no existe'), least: 3 },
  { go: fresh, board: 'AnadirRaizNueva', ...CARD, least: 12, but: { Personaje: KIND, Objeto: KIND } },
  { go: done, board: 'AnadirRaizHecho', within: 'vv-add-to-root ki-toast', drawnWithin: '.vv-toast', least: 1 },
  { go: alias, ...cell('Un nombre corto: alias'), least: 6 },
  { go: secret, ...cell('Un secreto: quién lo sabe'), least: 6 },
  { go: published, ...cell('En una parte publicada'), least: 4 },
  { go: saved, ...cell('Ya estaba guardado'), least: 4 },
  { go: sheet, board: 'AnadirRaizFicha', within: 'main', drawnWithin: 'main', least: 5, // «Añadir un campo» is now «Añadir una propiedad» (E135)
    but: { 'Nora Vance': PLACE, 'Iris Calloway': PLACE, Aparece: PLACE } },
]);
