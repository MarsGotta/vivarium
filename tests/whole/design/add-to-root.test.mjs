// gdd:E68 E69 E70 — «Añadir a una raíz» is drawn as its boards draw it (AnadirRaizElegir, AnadirRaizGuardar, AnadirRaizNueva,
// AnadirRaizHecho and the cells of AnadirRaizEstados), light and dark, by the words both say. What it writes is checked in the
// journeys.
import { card, drag, gone, openCard, openPart, pressIn, search, shows } from '../support/add-to-root.mjs';
import { inCanon, openCanon } from '../support/canon.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { choose } from '../support/notebook.mjs';
import { inRoots, openRoot } from '../support/roots.mjs';
import { boards, piece } from '../support/same-words.mjs';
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
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-notices ki-toast'))), Boolean, { message: 'the notice' });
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
  // A sentence kept as a quote, for the column beside the root.
  await openCard(browser, 1, 'la radio encendida');
  await search(browser, 'Nora Vance');
  await browser.keys(['Enter']);
  await shows(browser, 'Cita');
  await pressIn(browser, 'Cita', 'vv-keep-step');
  await pressIn(browser, 'Añadir', 'vv-keep-step .vv-ar-f');
  await gone(browser);
  await page(browser, 'click', 'Raíces', 'navigator');
  await openRoot(browser, 'Nora Vance');
  await eventually(() => browser.execute(() => document.querySelector('main h1')?.textContent ?? ''), (name) => name.includes('Nora'), { message: 'the page of the root' });
};

const CARD = { within: 'vv-root-card .vv-ar', drawnWithin: '[role="dialog"]' };
const cell = (title) => ({ board: 'AnadirRaizEstados', cell: title, within: 'vv-root-card .vv-ar' });

/** The space under each label of the card: only «Guardar como» stands close to what it names. */
const labelSpaces = ({ all }) => ({ 'under each label': all('.vv-ar-lab').map((label) => getComputedStyle(label).marginBottom).join(' ') });

const emptyList = ({ one, words }) => {
  const [said, search, create] = [words('No hay ninguna raíz con ese nombre.'), one('.vv-ar-s').getBoundingClientRect(), one('.vv-ar-new').getBoundingClientRect()];
  return { 'from the left of the card': said.left - search.left, 'under the search': said.top - search.bottom, 'over the offer to create': create.top - said.bottom };
};

const otherValue = ({ all, one, words }) => {
  const [first, second] = all('dd, .vv-meta + span').map((value) => value.getBoundingClientRect());
  return {
    'the weight of the title': getComputedStyle(one('strong, b')).fontWeight,
    'the values start at': first.left - words('En la ficha').left,
    'between the two values': second.top - first.bottom,
  };
};

const savedCheck = ({ one }) => ({ 'the check under the top': getComputedStyle(one('.vv-ar-b ki-icon')).marginTop });

/** A quote kept in the column of a root links to its source in moss, with no line under it and no dot of state. */
const keptSource = {
  measure: ({ all }) => ({ 'dots beside a kept quote': all('vv-root-kept .fact:not(.washed) .vv-st, aside[aria-label="Conexiones"] .vv-st').length }),
  measures: {
    app: { source: 'vv-root-kept .fact:not(.washed) button' }, drawn: { source: 'aside[aria-label="Conexiones"] a.vv-meta' },
    read: ({ source }, { css }) => ({ 'the line under the source': css(source, 'textDecorationLine'), 'the ink of the source': css(source, 'color') }),
  },
};

boards('E68 · «Añadir a una raíz», step by step', inDraft, [
  { go: offer, board: 'AnadirRaiz', within: 'vv-selection-bar .bar', drawnWithin: '[aria-label="Acciones sobre la selección"]', least: 3 },
  { go: first, board: 'AnadirRaizElegir', ...CARD, least: 6, but: { 'Nora Vance': LIT, Personaje: LIT } },
  { go: keep, board: 'AnadirRaizGuardar', ...CARD, least: 8, measure: labelSpaces },
  { go: conflict, ...cell('La ficha dice otra cosa'), least: 7, measure: otherValue },
  { go: unknown, ...cell('Ese nombre aún no existe'), least: 3, measure: emptyList },
  { go: fresh, board: 'AnadirRaizNueva', ...CARD, least: 12, but: { Personaje: KIND, Objeto: KIND } },
  { go: done, board: 'AnadirRaizHecho', within: 'vv-notices ki-toast', drawnWithin: '.vv-toast', least: 1 },
  { go: alias, ...cell('Un nombre corto: alias'), least: 6 },
  { go: secret, ...cell('Un secreto: quién lo sabe'), least: 6 },
  { go: published, ...cell('En una parte publicada'), least: 4 },
  { go: saved, ...cell('Ya estaba guardado'), least: 4, measure: savedCheck },
  { go: sheet, board: 'AnadirRaizFicha', within: 'main', drawnWithin: 'main', least: 5, ...keptSource, // «Añadir un campo» is now «Añadir una propiedad» (E135)
    but: { 'Nora Vance': PLACE, 'Iris Calloway': PLACE, Aparece: PLACE } },
]);

const inReading = (appearance, work) => inCanon(async (browser) => {
  await sizeViewport(browser, 1440, 900);
  await openCanon(browser);
  await work({ browser });
}, { appearance });

const selected = async ({ browser }) => {
  await drag(browser, 'vv-canon-reader', 'Te dejé la llave en el muelle.');
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-selection-offer [role="toolbar"]'))), Boolean, { message: 'the bar over the selection' });
};

boards('E68 · the bar over words that are read', inReading, [
  { go: selected, ...cell('Desde el chat o el canon'), within: 'vv-selection-offer', least: 2,
    measure: ({ one }) => ({ 'the corners of the bar': getComputedStyle(one('[role="toolbar"]')).borderTopLeftRadius }) },
]);

/** The part as AnadirRaizHecho leaves it, the panel folded as the board draws it, with the pointer on the mark. */
const pointedMark = async ({ browser }) => {
  await openCard(browser, 0, SENTENCE);
  await search(browser, 'Nora Vance');
  await browser.keys(['Enter']);
  await shows(browser, 'Dato de la ficha');
  await browser.keys(['Enter']);
  await gone(browser);
  await browser.execute(() => document.querySelector('header .panel-chip').click());
  await eventually(() => page(browser, 'shownText', 'panel'), (shown) => shown === null, { message: 'the panel folded' });
  // The webdriver moves the pointer without the events of coming onto an element.
  await browser.execute(() => document.querySelector('.ProseMirror .vv-root-mark').dispatchEvent(new PointerEvent('pointerenter')));
  await eventually(() => browser.execute(() => Boolean(document.querySelector('.vv-root-note'))), Boolean, { message: 'the card of the mark' });
};

const MARK = '.ProseMirror .vv-root-mark';
const DRAWN = 'main span[style*="left:-34px"]';
boards('E68 · the mark in the margin and its card', inDraft, [
  { go: pointedMark, board: 'AnadirRaizHecho', within: '.vv-root-note', drawnWithin: 'main .vv-pop', least: 0, pieces: [
    piece('the mark', MARK, DRAWN, ['width', 'height', 'border-top-left-radius', 'background-color', 'color', 'opacity']),
    piece('its place', MARK, DRAWN, ['top', 'left'], ['.ProseMirror p:has(.vv-root-mark)', 'main p:has(span[style*="left:-34px"])']),
    piece('its icon', `${MARK} ki-icon`, `${DRAWN} ki-icon`, ['width', 'height']),
    piece('the card', '.vv-root-note', 'main .vv-pop', ['width', 'padding-top', 'padding-left', 'font-size', 'line-height', 'background-color', 'box-shadow', 'border-top-left-radius']),
    piece('where the card stands', '.vv-root-note', 'main .vv-pop', ['top', 'left'], [MARK, DRAWN]),
    piece('the name in it', '.vv-root-note > b', 'main .vv-pop > b', ['font-weight']),
    piece('what was kept', '.vv-root-note > span', 'main .vv-pop > div', ['color']),
  ] },
]);
