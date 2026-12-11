// gdd:library-9 — The question about versions, «Próximas entregas» and the practice guide match their artboards, light and dark.
//
// Each test renders the artboards Biblioteca and EstadosOficio and EstadosBiblioteca (or their Oscuro twins) in WebKit at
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
 * What the drawing decides of the part of the library called `part` ('versions', 'deliveries' or 'guide'): the colors,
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
  if (part === 'deliveries') {
    const heading = [...document.querySelectorAll('span')].find((span) => span.textContent.trim() === 'Próximas entregas');
    const card = inApp ? document.querySelector('.upcoming') : heading.parentElement;
    const rows = [...card.children].slice(1, 3).map((row) => {
      const [icon, what, date] = row.children;
      return { row: look(row), icon: [icon.getAttribute('name'), getComputedStyle(icon).width], date: look(date), whatSize: getComputedStyle(what).fontSize };
    });
    return { card: look(card), title: look(card.children[0]), rows };
  }
  const bar = [...document.querySelectorAll('header ki-button')].find((button) => button.textContent.includes('Guía de práctica'));
  const row = [...document.querySelectorAll('ki-list-item')].find((item) => item.textContent.includes('Guía de práctica'));
  const secondary = row.querySelector('[slot="secondary"]');
  return {
    bar: [bar.getAttribute('variant'), bar.getAttribute('size'), bar.querySelector('ki-icon').getAttribute('name'), Math.round(bar.getBoundingClientRect().height)],
    row: [row.querySelector('ki-icon').getAttribute('name'), Math.round(row.getBoundingClientRect().height)],
    secondary: [secondary.textContent.trim(), getComputedStyle(secondary).fontSize, getComputedStyle(secondary).color],
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`the library's versions question, deliveries and practice guide match the ${appearance} artboards`, async () => {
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
      await eventually(() => browser.execute(() => document.querySelectorAll('.upcoming-line').length), (count) => count === 2, { message: 'two deliveries' });
      const compare = async (artboard, part) => {
        const drawing = await renderer.render(prefix + artboard);
        assert.deepEqual(await browser.execute(measure, part), await drawing.page.evaluate(measure, part), `${artboard} (${appearance})`);
      };
      await compare('EstadosBiblioteca', 'versions');
      await compare('EstadosOficio', 'deliveries');
      await compare('Biblioteca', 'guide');
    } finally {
      await app?.close();
      await renderer.close();
      removeSpace(space);
    }
  });
}
