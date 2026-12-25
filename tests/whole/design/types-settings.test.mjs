// gdd:types-1 — The boards of 24 December no longer draw the «Tipos» section of Ajustes, which the app keeps. It is held to what
// the boards say of every section: its heading as Ajustes draws one on its page, at 22 (the cells of AjustesSecciones draw it smaller,
// and the full screen wins), and a line with a rule above it, as AjustesSecciones draws each thing a section lists.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { openSection } from '../support/settings.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

/** The heading of a section and the first of its lines, on the drawing's «Apariencia» or on the app's «Tipos». */
function measure([heading, line]) {
  const title = getComputedStyle(document.querySelector(heading));
  const row = getComputedStyle(document.querySelector(line));
  return {
    heading: [title.fontSize, title.fontWeight, title.color],
    line: [row.display, row.alignItems, row.columnGap, row.borderTopWidth, row.borderTopColor, row.fontSize],
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`types-1 · the Tipos section reads as the sections of AjustesSecciones in ${appearance}`, async (t) => {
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
    const whole = (await renderer.render(`${prefix}Ajustes`)).page;
    const { heading } = await whole.evaluate(measure, ['h1', 'h1']);
    const board = (await renderer.render(`${prefix}AjustesSecciones`, { height: 2000 })).page;
    const { line } = await board.evaluate(measure, ['.st-h', '.st-line']);
    const drawn = { heading, line };
    await openSection(browser, 'Tipos', 'Añadir un tipo');
    await eventually(() => browser.execute(() => document.querySelectorAll('vv-types-settings .type').length), (count) => count > 0, { message: 'the tree\'s types' });
    const actual = await browser.execute(measure, ['vv-types-settings h2', 'vv-types-settings .type']);
    assert.deepEqual(actual, drawn);
    // Every button of the section is one of Kimen's, small: the row's own, and the one that adds a type.
    const sizes = await browser.execute(() => [...document.querySelectorAll('vv-types-settings section > div ki-button')].map((button) => button.getAttribute('size')));
    assert.ok(sizes.length > 1 && sizes.every((size) => size === 'xs' || size === 'sm'), `the buttons of the section: ${sizes.join(', ')}`);
  });
}
