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
  // P6 and the RaizSecreto board: no path is in sight, so no «Fuente».
  assert.equal(sources, 0, 'the page draws no file path');
};

const newPlace = async ({ browser }) => {
  await editInput(browser, 'ki-input[label="Buscar raíces"]', '');
  await choosePlace(browser);
  await editInput(browser, 'input[aria-label="Nombre de la raíz"]', 'Casa de Iris');
  const shown = await page(browser, 'shownText', 'editor');
  // RaizNueva shows no path: the file is named after the root when it is made.
  assert.doesNotMatch(shown, /\.md/, 'the new-root step names no file');
};

/**
 * The menu of new roots is drawn whole, never cut at the window's left edge. P26 (E146) made it offer templates, so its
 * words are no longer the ones design/canvas draws for types: only its place and its heading are checked here.
 */
const wholeMenu = async ({ browser }) => {
  await page(browser, 'click', 'Añadir raíz o grupo', 'navigator');
  const menu = await eventually(() => browser.execute(() => {
    const box = document.querySelector('.root-menu')?.getBoundingClientRect();
    return box ? { left: box.left, right: box.right, label: document.querySelector('.root-menu .vv-menu-label').textContent.trim() } : null;
  }), Boolean, { message: 'the add-root menu to open' });
  assert.ok(menu.left >= 0, `the menu starts inside the window (left ${menu.left})`);
  assert.ok(menu.right <= 1440, `the menu ends inside the window (right ${menu.right})`);
  assert.equal(menu.label, 'Nueva raíz');
  // EstadosNavegador: the heading in its own case, not in the capitals of the heading it hangs from, and «Nuevo grupo» with its icon.
  assert.deepEqual(await browser.execute(() => {
    const label = getComputedStyle(document.querySelector('.root-menu .vv-menu-label'));
    const group = [...document.querySelectorAll('.root-menu .vv-mi')].find((item) => item.textContent.trim() === 'Nuevo grupo');
    return { case: label.textTransform, spacing: label.letterSpacing, icon: group?.querySelector('ki-icon')?.getAttribute('name') ?? null };
  }), { case: 'none', spacing: 'normal', icon: 'folder-plus' });
};

/** RaizSecreto gives a secret a head and a list of fields of its own; the app heads every root as Raiz draws a person. */
/** The canvas of the six phases heads the right column in bold sentence case and writes who knows in ink; Raiz still has the older drawing. */
const HEADING = 'a heading of the right column is bold 13 in sentence case (canvas of the six phases)';
const INK = 'who knows it is written in ink, its state in grey (canvas of the six phases)';
const ONE_HEAD = 'the app draws a secret with the head every root has (Raiz), where RaizSecreto draws its own';

boards('roots-7 · a root, a secret and a new root', withRoots, [
  { go: nora, board: 'Raiz', within: 'main', drawnWithin: 'main', least: 13,
    but: { 'Las cartas': 'the board\'s is a link in a field this person lacks; the app\'s is the entry under «Sabe», in ink', Sabe: HEADING, Aparece: HEADING } },
  { go: secret, board: 'RaizSecreto', within: 'main', drawnWithin: 'main', least: 8,
    but: { 'Nora Vance': INK, 'Las cartas': ONE_HEAD, Alias: ONE_HEAD, cartas: ONE_HEAD, 'el fajo': ONE_HEAD, Fuente: ONE_HEAD } },
  { go: oneSource },
  // A new root shows only the properties its template marks (E134), and names no file (the canvas of the six phases); the
  // older drawing does both.
  { go: newPlace, board: 'RaizNueva', within: 'main', drawnWithin: 'main', least: 8 },
  { go: wholeMenu },
]);
