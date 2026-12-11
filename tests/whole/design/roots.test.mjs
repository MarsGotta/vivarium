// gdd:roots-7
// The search is measured from the tab strip, not from the top of the navigator: a work with no documents shows no documents
// section (owner decision of 2026-12-11, no empty zones), where the drawing's navigator lists four, and the fixture has none.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { choosePlace, editInput, inRoots, openRoot } from '../support/roots.mjs';
import { eventually, page } from '../support/ui.mjs';

function measure() {
  const main = document.querySelector('main');
  const title = main.querySelector('h1');
  const fields = getComputedStyle(main.querySelector('dl'));
  const box = getComputedStyle(main);
  const heading = getComputedStyle(title);
  const nav = document.querySelector('nav[aria-label="Navegador del árbol"]');
  const search = nav.querySelector('ki-input');
  const navBox = (nav.querySelector('ki-tabs') ?? nav).getBoundingClientRect();
  const searchBox = search.getBoundingClientRect();
  const mainBox = main.getBoundingClientRect();
  return {
    height: mainBox.height,
    width: mainBox.width,
    nav: nav.getBoundingClientRect().height,
    navWidth: navBox.width,
    searchTop: searchBox.top - navBox.top,
    searchWidth: searchBox.width,
    background: box.backgroundColor,
    navigator: getComputedStyle(nav).backgroundColor,
    inset: box.padding,
    family: heading.fontFamily.split(',')[0].replaceAll('"', ''),
    size: heading.fontSize,
    line: heading.lineHeight,
    weight: heading.fontWeight,
    fieldColumn: fields.gridTemplateColumns.split(' ')[0],
  };
}

function compare(app, drawing, description) {
  const differences = new Differences(description);
  for (const [name, expected] of Object.entries(drawing)) {
    if (typeof expected === 'number') differences.near(name, app[name], expected, 1);
    else differences.equal(name, app[name], expected);
  }
  differences.assertNone();
}

function measureKnowledgeRows() {
  const heading = [...document.querySelectorAll('main dt')].find((term) => term.textContent.trim() === 'Quién lo sabe');
  const list = heading.nextElementSibling;
  const row = getComputedStyle(list);
  const name = getComputedStyle(list.querySelector('a, .record-name'));
  return { direction: row.flexDirection, gap: row.rowGap, color: name.color, decoration: name.textDecorationLine };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`roots-7 · the Roots tab, root and new-root zones match the drawing in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const root = await renderer.render(`${prefix}Raiz`);
      const drawn = await root.page.evaluate(measure);
      const knowledgeRows = await root.page.evaluate(measureKnowledgeRows);
      const newRoot = await renderer.render(`${prefix}RaizNueva`);
      const drawnNew = await newRoot.page.evaluate(measure);

      await inRoots(async (browser) => {
        await sizeViewport(browser, 1440, 900);
        // The secrets sit below the fold at this size; the author finds this one by its alias.
        await editInput(browser, 'ki-input[label="Buscar raíces"]', 'cartas');
        await openRoot(browser, 'Las cartas');
        compare(await browser.execute(measure), drawn, 'The Roots tab and root card');
        compare(await browser.execute(measureKnowledgeRows), knowledgeRows, 'The rows of people who know a root');
        assert.equal(await browser.execute(() => document.querySelector('.root-row[aria-current="page"]').textContent.trim()), 'Las cartas');

        await choosePlace(browser);
        await editInput(browser, 'input[aria-label="Nombre de la raíz"]', 'Casa de Iris');
        await eventually(() => page(browser, 'shownText', 'editor'), (value) => value.includes('roots/places/casa-de-iris.md'), {
          message: 'the work-relative filename in the new-root step',
        });
        compare(await browser.execute(measure), drawnNew, 'The named Place template');

        // MenusRaices draws the type menu whole, labelled with the kit ("Especie · ..."), never cut at the window's left edge.
        await page(browser, 'click', 'Añadir raíz o grupo', 'navigator');
        const menu = await eventually(() => browser.execute(() => {
          const box = document.querySelector('.root-menu')?.getBoundingClientRect();
          return box ? { left: box.left, right: box.right, label: document.querySelector('.root-menu .vv-menu-label').textContent.trim() } : null;
        }), Boolean, { message: 'the add-root menu to open' });
        assert.ok(menu.left >= 0, `the menu starts inside the window (left ${menu.left})`);
        assert.ok(menu.right <= 1440, `the menu ends inside the window (right ${menu.right})`);
        assert.match(menu.label, /^Especie · \S/, 'the menu label names the kit');
      }, { appearance });
    } finally {
      await renderer.close();
    }
  });
}
