// gdd:library-trees-boards, gdd:library-10 — The library and what is done from it look as their boards draw them, light and dark (P2, P4; E78, E79, E80):
// Biblioteca, BibliotecaEstado, BibliotecaArchivados, BibliotecaBorrar, BibliotecaVacia, AnadirArbol and the cells of EstadosArbol.
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { launchApp } from '../support/app.mjs';
import { fakeClaude } from '../support/claude-review.mjs';
import { makeLibrary, writeTree } from '../support/library-space.mjs';
import { boards } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

/** The cells draw the dialogs small: BibliotecaBorrar is the one that says how a dialog looks. */
const SMALL = {
  Eliminar: 'the small button of the cell stands for the red one of BibliotecaBorrar',
  '¿Eliminar «Cuentos»?': 'BibliotecaBorrar draws the heading whole',
  '«Cuentos» sigue en su sitio': 'the same heading',
};
const NO_TRASH = '/private/var/empty/vivarium-no-trash';

const click = (browser, at, text = null) => eventually(() => browser.execute((selector, words) => {
  const found = [...document.querySelectorAll(selector)].find((item) => !words || item.textContent.trim().startsWith(words));
  found?.click();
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

boards('library-trees-1 · the trees, their states and the archive', inLibrary(), [
  { board: 'Biblioteca', within: 'vv-library', least: 20 },
  { go: ({ browser }) => openMenu(browser, 'poemas'), board: 'EstadosArbol', cell: 'Más acciones de un árbol', within: menu('poemas'), least: 4, but: { Abrir: 'drawn with the pointer on it' } },
  { go: async ({ browser }) => { await openMenu(browser, 'poemas'); await click(browser, '.vv-seg button', 'Archivados'); }, board: 'BibliotecaArchivados', within: 'vv-library', least: 6 },
  { go: async ({ browser }) => {
    await click(browser, '.vv-seg button', 'Tus árboles');
    await click(browser, '.order');
    await click(browser, 'vv-library-trees > .bar ki-menu-item', 'Estado');
    await click(browser, 'vv-tree-row[data-tree=cuentos] vv-tree-state ki-button');
  }, board: 'BibliotecaEstado', within: 'vv-library', least: 20, must: ['Idea', 'En curso', 'En revisión', 'En pausa', 'Terminado'] },
]);

boards('library-trees-2 · archiving and deleting', inLibrary({ env: { VIVARIUM_DEBUG_TRASH: NO_TRASH } }), [
  { go: ({ browser }) => fromMenu(browser, 'cuentos', 'Archivar'), board: 'EstadosArbol', cell: 'Archivar', within: 'vv-library', least: 1 },
  { go: async ({ browser }) => { await click(browser, 'vv-library vv-toast ki-button'); await fromMenu(browser, 'cuentos', 'Eliminar'); }, board: 'BibliotecaBorrar', within: 'vv-tree-removal', least: 3 },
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
  { go: ({ browser }) => click(browser, '.vv-seg button', 'Archivados'), board: 'EstadosArbol', cell: 'Nada archivado', within: 'vv-library', least: 2 },
]);
