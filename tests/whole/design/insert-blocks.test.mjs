// gdd:insert-1 — The menu that inserts a block and the menu of a block's handle read as Insertar, InsertarEstados and the
// catalogue of InsertarCatalogo draw them, and the blocks themselves as InsertarBloques does, in light and dark.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { openPart } from '../support/appearance.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { hoverBlock, openMenu } from '../support/blocks.mjs';
import { matchesMeasures } from '../support/board-ruler.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { FORM, drawnSpace, viewOf } from '../support/drawn.mjs';
import { offered, typeKeys } from '../support/insert.mjs';
import { markRow, pointedRow } from '../support/menu-rows.mjs';
import { PART_2 } from '../support/paths.mjs';
import { boards } from '../support/same-words.mjs';
import { makeSpace, removeSpace, text } from '../support/space.mjs';
import { eventually, page } from '../support/ui.mjs';

const MENU = '.slash-menu';

const inPart = (more = '') => async (appearance, work) => {
  const space = makeSpace();
  if (more) writeFileSync(path.join(space, PART_2), `${text(space, PART_2).trimEnd()}\n\n${more}`);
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

boards('E66, E67 · the menu that inserts a block', inPart(), [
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
    await markRow(browser, 'Añadir a una raíz…');
  }, board: 'InsertarEstados', cell: 'El asa de un bloque', within: 'ki-menu[open]', drawnWithin: '[data-chosen] [role="menu"]', least: 6,
    but: { 'Añadir a una raíz…': 'the cell draws this row hovered' }, measures: pointedRow },
  { go: async ({ browser }) => {
    await browser.execute(() => document.querySelector('ki-menu[open] ki-menu-item[value="turn"], ki-menu[open] ki-menu-item').shadowRoot.querySelector('[part="item"]').click());
    await eventually(() => browser.execute(() => [...document.querySelectorAll('ki-menu[open] ki-menu-item')].map((item) => item.textContent.trim())),
      (rows) => rows.includes('Título 2'), { message: 'the kinds a block turns into' });
    await markRow(browser, 'Título 2');
  }, board: 'InsertarEstados', cell: 'Convertir en', within: 'ki-menu[open]', drawnWithin: '[data-chosen] [role="menu"]', least: 6,
    but: { 'Título 2': 'the cell draws this row hovered', '##': 'on the hovered row' }, measures: pointedRow },
]);

test('InsertarEstados · what is typed after the «/» has the drawn room on its grey at both ends', async () => {
  const renderer = await artboardRenderer();
  let drawn;
  try {
    const board = (await renderer.render('InsertarEstados', { height: 2000 })).page;
    drawn = await board.evaluate(() => getComputedStyle(document.querySelector('.gi-f .vv-prose p span')).padding);
  } finally {
    await renderer.close();
  }
  await inPart()('light', async ({ browser }) => {
    await slash(browser, '/graf');
    assert.equal(await browser.execute(() => getComputedStyle(document.querySelector('.vv-ins-query')).padding), drawn);
  });
});

const BLOCKS = `- [x] Repasar la verja
- [ ] Buscar la canción del puerto

<details>
<summary>Cómo se organiza la regata</summary>

Martes y sábados, en la cofradía vieja.

</details>
`;

boards('E67 · the blocks in the text of a part', inPart(BLOCKS), [
  {
    go: async ({ browser }) => {
      // The board fills the box in ink; what she ticks is moss in the whole app (owner-decisions, 13 December; v1-spec 12).
      const [done, moss] = await eventually(() => browser.execute(() => {
        const box = document.querySelector(".vv-prose li[data-checked='true'] input");
        const probe = box?.parentElement.appendChild(Object.assign(document.createElement('i'), { style: 'color: var(--vv-moss)' }));
        const found = box && [getComputedStyle(box).backgroundColor, getComputedStyle(probe).color];
        probe?.remove();
        return found;
      }), Boolean, { message: 'the tasks of the part' });
      assert.equal(done, moss);
    },
    board: 'InsertarBloques', cell: 'Listas y tareas', within: ".vv-prose ul[data-type='taskList']", least: 2,
    measure: ({ all, words }) => {
      const [done, open] = all('ki-checkbox, input[type="checkbox"]').map((box) => box.shadowRoot?.querySelector('[part="control"]') ?? box);
      const [css, box, line] = [getComputedStyle(open), open.getBoundingClientRect(), words('Buscar la canción del puerto')];
      return {
        'a box': `${css.width} ${css.height} ${css.borderRadius} ${css.backgroundColor}`, 'its line': `${css.borderTopWidth} ${css.borderTopColor}`, 'the done one': getComputedStyle(done).width,
        'beside its words': line.left - box.right, 'under the middle of its words': (box.top + box.bottom - line.top - line.bottom) / 2,
        'from one task to the next': line.top - words('Repasar la verja').top,
      };
    },
  },
  {
    go: async ({ browser }) => {
      await browser.execute(() => document.querySelector('.vv-prose .vv-fold-toggle').click());
      await eventually(() => browser.execute(() => Boolean(document.querySelector('.vv-prose .vv-fold ki-icon[name="chevron-down"]'))), Boolean, { message: 'the folding block open' });
    },
    board: 'InsertarBloques', cell: 'Desplegable y aviso', within: '.vv-prose .vv-fold', least: 2,
    measure: ({ one, box, words }) => {
      const icon = getComputedStyle(one('ki-icon[name="chevron-down"]'));
      return { chevron: `${icon.width} ${icon.height} ${icon.color}`, 'beside its line': words('Cómo se organiza la regata').left - box('ki-icon[name="chevron-down"]').right };
    },
  },
  {
    go: async ({ browser }) => {
      await page(browser, 'caret', 0, 'end');
      await sleep(120);
      await browser.keys('Enter');
      await typeKeys(browser, '/Imagen');
      await eventually(() => offered(browser), (rows) => rows.join() === 'Imagen', { message: 'the picture in the menu' });
      await browser.keys('Enter');
      await eventually(() => browser.execute(() => Boolean(document.querySelector('.vv-media-waiting'))), Boolean, { message: 'the place of the picture' });
    },
    board: 'InsertarBloques', cell: 'Imagen: vacía y puesta', within: '.vv-media-waiting', least: 1,
    measure: ({ one }) => {
      const icon = getComputedStyle(one('ki-icon[name="image-plus"]'));
      return { icon: `${icon.width} ${icon.height} ${icon.color}` };
    },
  },
]);

// What no board of words says of a view of the roots and of a form: their rows, fills and names, measured.
const DRAWN_BLOCKS = [viewOf('tabla'), FORM];

async function measuredDrawn(appearance, what) {
  const space = drawnSpace({ part: DRAWN_BLOCKS });
  let app;
  try {
    app = await launchApp(space, { appearance });
    await openPart(app.browser);
    await sizeViewport(app.browser, 1440, 900);
    await eventually(() => app.browser.execute(() => Boolean(document.querySelector('.vv-drawn vv-roots-table tbody tr') && document.querySelector('.vv-drawn ki-input.name'))), Boolean, { message: 'the drawn blocks' });
    const renderer = await artboardRenderer();
    try {
      await what(app.browser, renderer);
    } finally {
      await renderer.close();
    }
  } finally {
    await app?.close();
    removeSpace(space);
  }
}

const rootsRows = (ruler, s) => {
  const [table, name, state] = [s.table, s.name, s.state].map((one) => document.querySelector(one));
  const host = table.closest('ki-table') ?? table;
  return {
    'the corner of the table': getComputedStyle(host.shadowRoot?.querySelector('[part="base"]') ?? host).borderTopLeftRadius,
    'the name': ruler.look(name, 'fontSize', 'lineHeight', 'fontWeight', 'color'),
    'behind the state': ruler.look(state, 'backgroundColor'),
    'the state': ruler.look(state, 'fontSize', 'color'),
  };
};

for (const appearance of ['light', 'dark']) {
  test(`E67 · a view of the roots, in a table, is drawn as InsertarBloques has it, in ${appearance}`, () => measuredDrawn(appearance, (browser, renderer) =>
    matchesMeasures(browser, renderer, 'the view of roots', {
      board: 'InsertarBloques', cell: 'Vista de raíces, en tabla', width: 1440, height: 1370, dark: appearance === 'dark', read: rootsRows,
      app: { table: '.vv-drawn vv-roots-table table', name: '.vv-drawn vv-roots-table .name', state: '.vv-drawn vv-roots-table td.state' },
      drawn: { table: '[data-chosen] table', name: '[data-chosen] table td span', state: '[data-chosen] table td.vv-meta' },
    })));
}

const formRows = (ruler, s) => {
  const [row, name, words, value] = [s.row, s.name, s.words, s.value].map((one) => document.querySelector(one));
  const inside = (el, part) => el.shadowRoot?.querySelector(`[part~="${part}"]`) ?? el;
  const said = inside(name, 'input');
  return {
    'the column of the names': ruler.round(ruler.box(value).left - ruler.box(row).left),
    'the name from the edge': ruler.round(ruler.box(said).left + parseFloat(getComputedStyle(said).paddingLeft) - ruler.box(row).left),
    'the name': ruler.look(said, 'fontSize', 'color'),
    'behind the name': `${ruler.look(inside(name, 'field'), 'backgroundColor')} · ${getComputedStyle(inside(name, 'field')).borderLeftWidth}`,
    'the size of a value': ruler.look(inside(value, words), 'fontSize'),
    'the box of a value': ruler.look(inside(value, 'field'), 'borderTopColor', 'borderTopWidth', 'backgroundColor'),
  };
};

for (const appearance of ['light', 'dark']) {
  test(`E67 · the names of a form to fill in are drawn as InsertarBloques has them, in ${appearance}`, () => measuredDrawn(appearance, (browser, renderer) =>
    matchesMeasures(browser, renderer, 'the form', {
      board: 'InsertarBloques', cell: 'Diagrama y ficha para rellenar', width: 1440, height: 1370, dark: appearance === 'dark', read: formRows,
      app: { row: '.vv-drawn .row', name: '.vv-drawn ki-input.name', words: 'input', value: '.vv-drawn .row ki-input:not(.name)' },
      drawn: { row: '[data-chosen] div[style*="120px"]', name: '[data-chosen] div[style*="120px"] > span', words: 'input', value: '[data-chosen] div[style*="120px"] > .vv-ar-inp' },
    })));
}
