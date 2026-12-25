// gdd:roots-7 — A root's page, a secret's and the new-root step match Raiz, RaizSecreto and RaizNueva, light and dark, by the words
// both say. A root says its source once, and the menu of the roots is whole in the window, labelled with the kit (MenusRaices).
import assert from 'node:assert/strict';
import { sizeViewport } from '../support/design-page.mjs';
import { choosePlace, editInput, inRoots, openRoot } from '../support/roots.mjs';
import { boards } from '../support/same-words.mjs';
import { eventually, page } from '../support/ui.mjs';

const withRoots = (appearance, work) => inRoots(async (browser) => {
  await sizeViewport(browser, 1440, 900);
  await work({ browser });
}, { appearance });

const nora = ({ browser }) => openRoot(browser, 'Nora Vance');

/** The secrets sit below the fold at this size; the author finds this one by its alias. */
const secret = async ({ browser }) => {
  await editInput(browser, 'ki-input[label="Buscar raíces"]', 'cartas');
  await openRoot(browser, 'Las cartas');
};

const oneSource = async ({ browser }) => {
  const sources = await browser.execute(() => [...document.querySelectorAll('main h3, main dl dt')].filter((item) => item.textContent.trim() === 'Fuente').length);
  assert.equal(sources, 1, 'the page says its source once');
};

const newPlace = async ({ browser }) => {
  await editInput(browser, 'ki-input[label="Buscar raíces"]', '');
  await choosePlace(browser);
  await editInput(browser, 'input[aria-label="Nombre de la raíz"]', 'Casa de Iris');
  await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('roots/places/casa-de-iris.md'), {
    message: 'the work-relative filename in the new-root step',
  });
};

/** MenusRaices draws the type menu whole, labelled with the kit («Especie · …»), never cut at the window's left edge. */
const wholeMenu = async ({ browser }) => {
  await page(browser, 'click', 'Añadir raíz o grupo', 'navigator');
  const menu = await eventually(() => browser.execute(() => {
    const box = document.querySelector('.root-menu')?.getBoundingClientRect();
    return box ? { left: box.left, right: box.right, label: document.querySelector('.root-menu .vv-menu-label').textContent.trim() } : null;
  }), Boolean, { message: 'the add-root menu to open' });
  assert.ok(menu.left >= 0, `the menu starts inside the window (left ${menu.left})`);
  assert.ok(menu.right <= 1440, `the menu ends inside the window (right ${menu.right})`);
  assert.match(menu.label, /^Especie · \S/, 'the menu label names the kit');
};

/** RaizSecreto gives a secret a head and a list of fields of its own; the app heads every root as Raiz draws a person. */
const ONE_HEAD = 'the app draws a secret with the head every root has (Raiz), where RaizSecreto draws its own';

boards('roots-7 · a root, a secret and a new root', withRoots, [
  { go: nora, board: 'Raiz', within: 'main', drawnWithin: 'main', least: 14,
    but: { 'Las cartas': 'the board\'s is a link in a field this person lacks; the app\'s is the entry under «Sabe», in ink' } },
  { go: secret, board: 'RaizSecreto', within: 'main', drawnWithin: 'main', least: 9,
    but: { 'Las cartas': ONE_HEAD, Alias: ONE_HEAD, cartas: ONE_HEAD, 'el fajo': ONE_HEAD, Fuente: ONE_HEAD } },
  { go: oneSource },
  { go: newPlace, board: 'RaizNueva', within: 'main', drawnWithin: 'main', least: 14 },
  { go: wholeMenu, board: 'MenusRaices', cell: 'Nueva raíz · elegir tipo', within: '.root-menu', least: 7, but: { Lugar: 'drawn with the pointer on it' } },
]);
