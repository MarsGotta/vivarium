// gdd:library-9 — The question about versions, the card's «Próxima entrega prevista» and the practice guide's button match their artboards,
// light and dark. The library lists no deliveries since the decision of 13 December (PropBiblioteca): the card of the tree says its next one.
//
// Each test renders the artboards Biblioteca and EstadosBiblioteca (or their Oscuro twins) in WebKit at
// 1440×900, opens the library in the app in the same appearance, with a planned delivery, a practice guide and no
// repository, and compares the computed styles of what the drawing decides in the app and in the drawing.
import assert from 'node:assert/strict';
import { readFileSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { seedDate } from '../support/appearance.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { NOW_GUIDE, waitForVersionsCard, writeGuide } from '../support/library-entry.mjs';
import { CHAPTER_5, PART_2 } from '../support/paths.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, waitForLibrary } from '../support/ui.mjs';

/**
 * What the drawing decides of the part of the library called `part` ('versions', 'delivery' or 'guide'): the colors,
 * type, corners, shadow, padding and gaps of its boxes, read inside the app's page or the artboard's. The function
 * is sent to the page as plain source, so everything it needs is inside it.
 */
function measure(part) {
  const look = (el) => {
    const css = getComputedStyle(el);
    return {
      color: css.color, background: css.backgroundColor, fontSize: css.fontSize, fontWeight: css.fontWeight, lineHeight: css.lineHeight,
      radius: css.borderTopLeftRadius, shadow: css.boxShadow, border: `${css.borderTopWidth} ${css.borderTopColor}`,
      padding: [css.paddingTop, css.paddingRight, css.paddingBottom, css.paddingLeft].join(' '), gap: css.rowGap,
    };
  };
  const inApp = Boolean(document.querySelector('vv-library'));
  if (part === 'versions') {
    const sheet = inApp ? document.querySelector('.versions') : document.querySelectorAll('.st-sheet')[1];
    const [title, body, actions] = sheet.children;
    const buttons = [...actions.querySelectorAll('ki-button')].map((button) => [button.textContent.trim(), button.getAttribute('variant'), button.getAttribute('size')]);
    return { sheet: look(sheet), title: look(title), body: look(body), buttons, actions: getComputedStyle(actions).columnGap };
  }
  if (part === 'delivery') {
    // The card's line «Próxima entrega prevista: …», on the large card of the tree in progress.
    const line = [...document.querySelectorAll('.vv-work-foot span')].find((span) => span.textContent.trim().startsWith('Próxima entrega prevista'));
    return { line: look(line), foot: look(line.parentElement), listed: Boolean(document.querySelector('.upcoming')) };
  }
  const bar = [...document.querySelectorAll('header ki-button')].find((button) => button.textContent.includes('Guía de práctica'));
  return { bar: [bar.getAttribute('variant'), bar.getAttribute('size'), bar.querySelector('ki-icon').getAttribute('name'), Math.round(bar.getBoundingClientRect().height)] };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`the library's versions question, the card's next delivery and the practice guide match the ${appearance} artboards`, async () => {
    const space = makeSpace({ gitRepo: false });
    writeGuide(space, NOW_GUIDE);
    writeFileSync(path.join(space, CHAPTER_5, 'part-3.md'), readFileSync(path.join(space, PART_2), 'utf8').replace('x-vivarium-order: 2', 'x-vivarium-order: 3'));
    seedDate(space, '2031-12-12');
    seedDate(space, '2020-12-05', `${CHAPTER_5}/part-3.md`);
    const renderer = await artboardRenderer();
    let app;
    try {
      app = await launchApp(space, { appearance });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await waitForLibrary(browser);
      await waitForVersionsCard(browser);
      await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-tree-card .featured .delivery'))), Boolean, { message: 'the card\'s next delivery' });
      const compare = async (artboard, part) => {
        const drawing = await renderer.render(prefix + artboard);
        assert.deepEqual(await browser.execute(measure, part), await drawing.page.evaluate(measure, part), `${artboard} (${appearance})`);
      };
      await compare('EstadosBiblioteca', 'versions');
      await compare('Biblioteca', 'delivery');
      await compare('Biblioteca', 'guide');
    } finally {
      await app?.close();
      await renderer.close();
      removeSpace(space);
    }
  });
}
