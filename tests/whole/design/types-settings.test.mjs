// gdd:types-1 — The «Tipos» section of Ajustes is drawn in AjustesSecciones (and its dark twin): its title, its words, the tree's
// list, each type's row with its buttons, and the button that adds one.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { openSection } from '../support/settings.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

// Read on the drawing's frame and on the app's section, by the words each element carries, so that what the app must
// have comes from the drawing. Spacing is the gap between one piece and the next, because the frames around them differ.
function measure(rootSelector) {
  const root = rootSelector === 'frame'
    ? [...document.querySelectorAll('.st-frame')].find((frame) => frame.querySelector('h2')?.textContent.trim() === 'Tipos')
    : document.querySelector(rootSelector);
  const norm = (text) => text.replace(/\s+/g, ' ').trim();
  const row = root.querySelector('.type, .st-type');
  const leaf = (within, test) => [...within.querySelectorAll('*')].find((element) => !element.children.length && test(norm(element.textContent)));
  const heading = root.querySelector('h2');
  const intro = leaf(root, (text) => text.startsWith('Cada rama puede tener un tipo'));
  const select = root.querySelector('ki-select');
  const name = row.querySelector('span');
  const meta = row.querySelector('.vv-meta');
  const add = [...root.querySelectorAll('ki-button')].find((button) => norm(button.textContent) === 'Añadir un tipo');
  const style = (element) => {
    const css = getComputedStyle(element);
    return [css.fontFamily, css.fontSize, css.lineHeight, css.fontWeight, css.color].join('|');
  };
  const box = (element) => element.getBoundingClientRect();
  const rowStyle = getComputedStyle(row);
  const buttons = [...row.querySelectorAll('ki-button')].map((button) => [norm(button.textContent), button.getAttribute('variant'), button.getAttribute('size')]);
  return {
    heading: [norm(heading.textContent), style(heading)],
    intro: [norm(intro.textContent), style(intro)],
    select: [select.getAttribute('label') ?? select.label, select.getAttribute('size') ?? select.size],
    row: [rowStyle.display, rowStyle.flexWrap, rowStyle.alignItems, rowStyle.columnGap, rowStyle.paddingTop, rowStyle.paddingBottom, rowStyle.borderTopWidth, rowStyle.borderTopColor, Math.round(box(row).height)],
    name: [norm(name.textContent), style(name)],
    meta: [style(meta), meta.className.includes('vv-meta')],
    buttons,
    add: [add.getAttribute('variant'), add.getAttribute('size')],
    gaps: [box(intro).top - box(heading).bottom, box(select).top - box(intro).bottom, box(row).top - box(select).bottom, box(add).top - box([...root.querySelectorAll('.type, .st-type')].at(-1)).bottom]
      .map(Math.round),
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`types-1 · the Tipos section matches AjustesSecciones in ${appearance}`, async (t) => {
    const renderer = await artboardRenderer();
    const space = makeSpace();
    const app = await launchApp(space, { appearance });
    t.after(async () => {
      await app.close();
      await renderer.close();
      removeSpace(space);
    });
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await waitForLibrary(browser);
    const board = (await renderer.render(`${prefix}AjustesSecciones`, { height: 2000 })).page;
    const drawn = await board.evaluate(measure, 'frame');
    await openSection(browser, 'Tipos', 'Añadir un tipo');
    await eventually(() => browser.execute(() => document.querySelectorAll('vv-types-settings .type').length), (count) => count > 0, { message: 'the tree\'s types' });
    const actual = await browser.execute(measure, 'vv-types-settings section');
    // The words a type's row says depend on the tree it is read in; its look does not.
    for (const part of ['heading', 'intro', 'select', 'meta', 'add', 'gaps']) assert.deepEqual(actual[part], drawn[part], `Tipos: ${part} in ${appearance}`);
    assert.deepEqual(actual.row.slice(0, 8), drawn.row.slice(0, 8), `Tipos: a type's row in ${appearance}`);
    assert.deepEqual(actual.name[1], drawn.name[1], `Tipos: the name of a type in ${appearance}`);
    assert.deepEqual(actual.buttons.map(([, variant, size]) => [variant, size]), drawn.buttons.slice(0, actual.buttons.length).map(([, variant, size]) => [variant, size]), `Tipos: the row's buttons in ${appearance}`);
  });
}
