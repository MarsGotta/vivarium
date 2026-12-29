// gdd:E152 (AjustesArbol): the rows of «Ajustes del árbol» in their order, in two columns inside 820 px, in light and dark.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { act } from '../support/library-page.mjs';
import { authorSession, click, treeDetails } from '../support/new-tree.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

const measure = (browser) => browser.execute(() => {
  const pane = document.querySelector('vv-tree-settings');
  const page = pane?.querySelector('.page');
  if (!page) return null;
  const title = getComputedStyle(page.querySelector('h1'));
  return {
    rows: [...page.querySelectorAll('.row h2')].map((heading) => heading.textContent.trim()),
    columns: [...page.querySelectorAll('.row')].every((row) => getComputedStyle(row).gridTemplateColumns.startsWith('200px ')),
    narrow: page.querySelector('.row').getBoundingClientRect().width <= 820,
    overflow: pane.scrollWidth > pane.clientWidth,
    serif: title.fontFamily.includes('Literata'),
  };
});

for (const appearance of ['light', 'dark']) {
  test(`E152 · «Ajustes del árbol» keeps the board's rows and measures, ${appearance}`, async () => {
    const space = makeSpace();
    const session = authorSession();
    let app;
    try {
      app = await session.launch(space, space, appearance);
      const { browser } = app;
      await waitForLibrary(browser);
      await treeDetails(browser, 'Pan de casa');
      await click(browser, 'Libre');
      await click(browser, 'Bloques y temas');
      await click(browser, 'Continuar');
      await click(browser, 'Crear el árbol');
      await waitForLibrary(browser, 'Pan de casa');
      await act(browser, 'pan-de-casa', 'Ajustes del árbol…');
      assert.deepEqual(await eventually(() => measure(browser), Boolean, { message: 'Ajustes del árbol' }), {
        rows: ['Especie', 'Cómo se divide', 'Números', 'El orden se llama', 'Cómo sale', 'Al publicar', 'Un guion al empezar', 'Vistas del Árbol'],
        columns: true,
        narrow: true,
        overflow: false,
        serif: true,
      });
    } finally {
      await app?.close();
      session.close();
      removeSpace(space);
    }
  });
}
