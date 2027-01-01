// gdd:library-trees-boards, gdd:library-10 — The library and what is done from it look as their boards draw them, light and dark (P2, P4; E78, E79, E80):
// Biblioteca, BibliotecaEstado, BibliotecaArchivados, BibliotecaBorrar, BibliotecaVacia, AnadirArbol and the cells of EstadosArbol.
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { makeLibrary, writeTree } from '../support/library-space.mjs';
import { markRow, pointedRow } from '../support/menu-rows.mjs';
import { boards } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';
import { slow } from '../support/waits.mjs';

/** The cells draw the dialogs small: BibliotecaBorrar is the one that says how a dialog looks. */
const SMALL = {
  Eliminar: 'the small button of the cell stands for the red one of BibliotecaBorrar',
  '¿Eliminar «Cuentos»?': 'BibliotecaBorrar draws the heading whole',
  '«Cuentos» sigue en su sitio': 'the same heading',
};
const NO_TRASH = '/private/var/empty/vivarium-no-trash';

const click = (browser, at, text = null) => eventually(() => browser.execute((selector, words) => {
  const found = [...document.querySelectorAll(selector)].find((item) => !words || item.textContent.trim().startsWith(words));
  (found?.localName === 'ki-segment' ? found.shadowRoot.querySelector('button') : found)?.click();
  return found !== undefined;
}, at, text), Boolean, { message: `${at} «${text ?? ''}»` });

const inLibrary = ({ options = {}, env = {}, cards = 5, prepare } = {}) => async (appearance, work) => {
  const space = makeLibrary(options);
  const fake = fakeClaude();
  prepare?.(space);
  const app = await launchApp(space, { appearance, env: { ...fake.env, ...env } });
  try {
    await eventually(() => app.browser.execute(() => document.querySelectorAll('vv-tree-card').length), (count) => count >= cards, { message: 'the cards' });
    await work({ app, browser: app.browser, space });
  } finally {
    await app.close();
    fake.close();
    removeSpace(space);
  }
};

const menu = (tree) => `[data-tree=${tree}] vv-tree-menu`;
const openMenu = (browser, tree) => click(browser, `${menu(tree)} ki-icon-button`);
const fromMenu = async (browser, tree, action) => {
  await openMenu(browser, tree);
  await click(browser, `${menu(tree)} ki-menu-item`, action);
};

/** What no words compare: the name of the space, which the board says another, and the room «⋯» keeps in the tree in progress. */
const spacing = {
  app: { name: 'h1', resume: '.featured ki-button.resume', more: '.featured vv-tree-menu ki-icon-button' },
  drawn: { name: 'h1', resume: '.bb-card > a', more: '.bb-card > ki-icon-button' },
  read: ({ name, resume, more }, { box, css }) => ({
    'its letters': css(name, 'letterSpacing'),
    'from «Seguir en…» to «⋯»': box(more).left - box(resume).right,
  }),
};

/** The row of the state a tree is at, in the menu of states: where its name starts and where its check stands. */
const chosenState = {
  app: { row: 'vv-tree-state ki-menu-item[checked]', name: 'vv-tree-state ki-menu-item[checked] .name', check: 'vv-tree-state ki-menu-item[checked] >>> [part~="check"]' },
  drawn: { row: '.bb-e:has(ki-icon)', name: '.bb-e:has(ki-icon) > span:nth-of-type(2)', check: '.bb-e ki-icon' },
  read: ({ row, name, check }, { box }) => ({
    'from the edge of the row to the name': box(name).left - box(row).left,
    'from the check to the end of the row': box(row).right - box(check).right,
    'from the middle of the name to the middle of the check': (box(check).top + box(check).bottom - box(name).top - box(name).bottom) / 2,
  }),
};

boards('library-trees-1 · the trees, their states and the archive', inLibrary(), [
  { board: 'Biblioteca', within: 'vv-library', least: 20, measures: spacing },
  { go: async ({ browser }) => {
    await openMenu(browser, 'poemas');
    await markRow(browser, 'Abrir');
  }, board: 'EstadosArbol', cell: 'Más acciones de un árbol', within: menu('poemas'), least: 4, but: { Abrir: 'drawn with the pointer on it' }, measures: pointedRow },
  { go: async ({ browser }) => { await openMenu(browser, 'poemas'); await click(browser, '.vv-seg ki-segment', 'Archivados'); }, board: 'BibliotecaArchivados', within: 'vv-library', least: 6 },
  { go: async ({ browser }) => {
    await click(browser, '.vv-seg ki-segment', 'Tus árboles');
    await click(browser, '.order');
    await click(browser, 'vv-library-trees > .bar ki-menu-item', 'Estado');
    await click(browser, 'vv-tree-row[data-tree=cuentos] vv-tree-state ki-button');
  }, board: 'BibliotecaEstado', within: 'vv-library', least: 20, must: ['Idea', 'En curso', 'En revisión', 'En pausa', 'Terminado'] },
  // The menu still open, against the cell that draws it: the board of the Biblioteca draws it closed.
  { board: 'EstadosArbol', cell: 'Los cinco estados', within: 'vv-library', least: 10, measures: chosenState, but: {
    'En curso': 'the cell draws it as the state of its tree',
    'En pausa': 'the state of this tree, set apart as the cell sets apart «En curso»',
  } },
]);

boards('library-trees-2 · archiving and deleting', inLibrary({ env: { VIVARIUM_DEBUG_TRASH: NO_TRASH } }), [
  { go: ({ browser }) => fromMenu(browser, 'cuentos', 'Archivar'), board: 'EstadosArbol', cell: 'Archivar', within: 'vv-library', least: 1 },
  { go: async ({ browser }) => { await click(browser, 'vv-notices ki-button'); await fromMenu(browser, 'cuentos', 'Eliminar'); }, board: 'BibliotecaBorrar', within: 'vv-tree-removal', least: 3 },
  { board: 'EstadosArbol', cell: 'Eliminar', within: 'vv-tree-removal', least: 4, but: SMALL },
  { go: ({ browser }) => click(browser, 'vv-tree-removal ki-button', 'Eliminar'), board: 'EstadosArbol', cell: 'No se ha podido eliminar', within: 'vv-tree-removal', least: 2, but: SMALL },
]);

const folders = (space) => {
  const file = (at, text) => {
    mkdirSync(path.dirname(path.join(space, at)), { recursive: true });
    writeFileSync(path.join(space, at), text);
  };
  file('cuaderno-azul/biblia/01-iris.md', '# Iris\n\nLa farera.\n');
  file('cuaderno-azul/tono.md', '# Tono\n\nSereno.\n');
  for (const n of [1, 2, 3]) file(`cuaderno-azul/manuscrito/capitulo-${n}.md`, `# Capítulo ${n}\n\nLa marea llegó tarde.\n`);
  writeTree(space, { id: 'el-faro', title: 'El faro', kit: 'short-prose', texts: ['Uno', 'Dos'] });
  for (const n of [1, 2, 3, 4, 5, 6]) file(`recetas-y-notas/nota-${n}.txt`, 'pan\n');
};
const importing = ({ browser }) => click(browser, 'vv-library .actions ki-button', 'Importar');

boards('library-trees-3 · «Añadir árbol» with folders to add', inLibrary({ prepare: folders }), [
  { go: importing, board: 'AnadirArbol', within: 'vv-add-tree', least: 8 },
  { go: ({ browser }) => click(browser, 'vv-folder-offers .folder', 'recetas-y-notas').catch(() => undefined), board: 'EstadosArbol', cell: 'La carpeta no se reconoce', within: 'vv-add-tree', least: 2 },
]);

boards('library-trees-4 · «Añadir árbol» with nothing new', inLibrary(), [
  { go: importing, board: 'EstadosArbol', cell: 'Añadir árbol: nada nuevo', within: 'vv-add-tree', least: 3 },
]);

boards('library-trees-5 · an archive with nothing in it', inLibrary({ options: { trees: [] }, cards: 1 }), [
  { go: ({ browser }) => click(browser, '.vv-seg ki-segment', 'Archivados'), board: 'EstadosArbol', cell: 'Nada archivado', within: 'vv-library', least: 2 },
]);

/** The bars that stand for the folders still being looked for: how wide each is. */
const bars = ({ all }) => ({ wide: all('.vv-sk:not([data-t])').map((bar) => Math.round(bar.getBoundingClientRect().width)).join(', ') });

boards('library-trees-6 · «Añadir árbol» while it looks', inLibrary(), [
  { go: async ({ browser }) => {
    await slow(browser, 'folder_offers', 8000);
    await importing({ browser });
  }, board: 'EstadosArbol', cell: 'Añadir árbol: buscando', within: 'vv-add-tree', least: 1, but: { 'Añadir árbol': 'the cell draws the heading small' }, measure: bars },
]);

/** A folder of her downloads, which the system's panel chooses. */
const fromOutside = async (appearance, work) => {
  const downloads = mkdtempSync(path.join(tmpdir(), 'vivarium-away-')), away = path.join(downloads, 'Descargas', 'cuaderno-azul');
  mkdirSync(path.join(away, 'manuscrito'), { recursive: true });
  writeFileSync(path.join(away, 'manuscrito', 'capitulo-1.md'), '# Capítulo 1\n\nLa marea.\n');
  try {
    await inLibrary({ env: { VIVARIUM_DEBUG_PICK_FOLDER: away } })(appearance, work);
  } finally {
    rmSync(downloads, { recursive: true, force: true });
  }
};

/** The two ways in: their rings, and how far one answer stands from what is over it. */
const ways = {
  app: { why: 'p', ring: 'input:checked', empty: 'input:not(:checked)', small: 'label small' },
  drawn: { why: '.gi-f > p', ring: '.vv-ar-r[data-on] > i', empty: '.vv-ar-r:not([data-on]) > i', small: '.vv-ar-r small' },
  read: ({ why, ring, empty, small }, { box, css }) => ({
    'the empty ring': css(empty, 'borderTopColor'),
    'how thick': css(empty, 'borderTopWidth'),
    'from the words over them to the first ring': box(ring).top - box(why).bottom,
    'from one ring to the next': box(empty).top - box(ring).top,
    'the small line': css(small, 'lineHeight'),
  }),
};

boards('library-trees-7 · a folder from outside the space', fromOutside, [
  { go: async ({ browser }) => {
    await importing({ browser });
    await click(browser, 'vv-add-tree ki-button', 'Elegir otra carpeta…');
  }, board: 'EstadosArbol', cell: 'Está fuera del espacio de autoría', within: 'vv-add-tree', least: 1, but: { 'cuaderno-azul está en Descargas': 'the cell draws the heading small' }, measures: ways },
]);
