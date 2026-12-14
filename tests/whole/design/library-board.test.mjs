// gdd:library-10 — The library matches PropBiblioteca (Biblioteca.dc.html and its dark twin): the header with the three buttons, the
// space's name and «Nuevo árbol», the large card of the tree in progress and the grid of the other trees.
//
// Each test renders the artboard in WebKit at 1440×900, opens the library in the app in the same appearance with the tree in progress
// and two more trees, and compares what the drawing decides in both: the colors, type, corners, padding and gaps of its boxes.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { NOW_GUIDE, writeGuide } from '../support/library-entry.mjs';
import { WHERE, whereWeAreFile } from '../support/resume.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

/** What the drawing decides of the library, read inside the app's page or the artboard's. Sent to the page as plain source. */
function measure() {
  const look = (el) => {
    if (!el) return null;
    const css = getComputedStyle(el);
    const icon = el.querySelector('ki-icon');
    return {
      color: css.color, background: css.backgroundColor, fontFamily: el.localName.startsWith('ki-') ? null : css.fontFamily, fontSize: css.fontSize,
      fontWeight: css.fontWeight, lineHeight: css.lineHeight, radius: css.borderTopLeftRadius,
      border: `${css.borderTopWidth} ${css.borderTopStyle} ${css.borderTopColor}`,
      padding: [css.paddingTop, css.paddingRight, css.paddingBottom, css.paddingLeft].join(' '), gap: `${css.rowGap} ${css.columnGap}`,
      variant: el.getAttribute('variant'), size: el.getAttribute('size'), icon: icon && icon.getAttribute('name'),
    };
  };
  const buttons = (root) => [...root.querySelectorAll('ki-button')].map((button) => [button.textContent.trim(), button.getAttribute('variant'), button.getAttribute('size'), button.querySelector('ki-icon')?.getAttribute('name') ?? null]);
  const header = document.querySelector('header');
  const main = document.querySelector('main');
  const cards = [...document.querySelectorAll('.vv-work')];
  const featured = cards[0];
  const grid = cards[1];
  return {
    header: { box: look(header), title: look(header.querySelector(':scope > span')), buttons: buttons(header).filter(([text]) => ['Tu voz', 'Guía de práctica', 'Ajustes'].includes(text)) },
    main: look(main),
    eyebrow: look(main.querySelector('.vv-eyebrow')),
    heading: look(main.querySelector('h1')),
    state: look(featured.querySelector('p')),
    newTree: buttons(main).filter(([text]) => text === 'Nuevo árbol'),
    label: look([...main.querySelectorAll('p')].find((item) => item.textContent.trim() === 'Seguir escribiendo')),
    featured: { box: look(featured), title: look(featured.querySelector('h2')), badge: look(featured.querySelector('ki-badge')), foot: look(featured.querySelector('.vv-work-foot')), buttons: buttons(featured) },
    grid: { box: look(grid), title: look(grid.querySelector('h2')) },
  };
}

function oneTree(space, id, title, outline) {
  mkdirSync(path.join(space, id), { recursive: true });
  writeFileSync(path.join(space, id, 'index.md'), `---\nokf_version: "0.3"\ntitle: ${title}\n---\n${outline}`);
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`library-10 · the library matches the ${appearance} artboard of PropBiblioteca`, async () => {
    const space = makeSpace();
    oneTree(space, 'poemas', 'Poemas', '');
    writeGuide(space, NOW_GUIDE);
    writeFileSync(path.join(space, WHERE), whereWeAreFile('El episodio 4 está entero salvo 8 (III) y (IV). Mañana sale 8 (IV); la parte nueva se decidió el 12 por la noche.'));
    const renderer = await artboardRenderer();
    let app;
    try {
      app = await launchApp(space, { appearance });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await waitForLibrary(browser);
      await eventually(() => browser.execute(() => document.querySelectorAll('.vv-work').length), (count) => count >= 2, { message: 'the featured card and a tree of the grid' });
      const drawing = await renderer.render(`${prefix}Biblioteca`);
      const drawn = await drawing.page.evaluate(measure);
      const actual = await browser.execute(measure);
      assert.deepEqual(actual.header.buttons, drawn.header.buttons, `header buttons (${appearance})`);
      assert.deepEqual(actual.newTree, drawn.newTree, `Nuevo árbol (${appearance})`);
      assert.deepEqual(actual.featured.buttons.map(([, variant, size]) => [variant, size]), drawn.featured.buttons.map(([, variant, size]) => [variant, size]), `the card's button (${appearance})`);
      // What the drawing decides of each box; the buttons were compared above and their text comes from the data of each side.
      const boxes = ({ buttons, ...rest }) => rest;
      for (const part of ['main', 'eyebrow', 'heading', 'state', 'label', 'grid']) assert.deepEqual(actual[part], drawn[part], `${part} (${appearance})`);
      assert.deepEqual(boxes(actual.header), boxes(drawn.header), `header (${appearance})`);
      assert.deepEqual(boxes(actual.featured), boxes(drawn.featured), `the tree in progress (${appearance})`);
    } finally {
      await app?.close();
      await renderer.close();
      removeSpace(space);
    }
  });
}

/** What TraerNada decides of the bring-in when nothing in the space is left to bring: the heading, the calm note and «Atrás». */
function measureNothing() {
  const look = (el) => {
    if (!el) return null;
    const css = getComputedStyle(el);
    return [css.fontFamily.split(',')[0], css.fontSize, css.lineHeight, css.fontWeight, css.color, css.maxWidth].join('|');
  };
  const section = document.querySelector('.choose');
  const back = [...document.querySelectorAll('ki-button')].find((button) => button.textContent.trim() === 'Atrás');
  return {
    heading: look(section?.querySelector('h1')),
    note: look(section?.querySelector('.nothing')),
    gap: section ? getComputedStyle(section).rowGap : null,
    back: back ? [back.getAttribute('variant'), back.getAttribute('size')].join('|') : null,
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  // The design review of December (R44): «Traer un árbol existente» is always a card of the grid, so it opens the bring-in
  // even when the space holds nothing to bring, and the page then says so calmly instead of standing empty.
  test(`library-10 · the bring-in with nothing to bring matches ${prefix}TraerNada in ${appearance}`, async () => {
    const space = makeSpace();
    const renderer = await artboardRenderer();
    let app;
    try {
      app = await launchApp(space, { appearance });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await waitForLibrary(browser);
      await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-library .bring-in'))), Boolean, { message: 'the card to bring a tree in' });
      await browser.execute(() => document.querySelector('vv-library .bring-in').click());
      const actual = await eventually(() => browser.execute(measureNothing), (now) => now.note !== null, { message: 'the calm page with nothing to bring' });
      const drawing = await renderer.render(`${prefix}TraerNada`);
      const drawn = await drawing.page.evaluate(measureNothing);
      assert.deepEqual(actual, drawn, `the bring-in with nothing to bring (${appearance})`);
    } finally {
      await app?.close();
      await renderer.close();
      removeSpace(space);
    }
  });
}
