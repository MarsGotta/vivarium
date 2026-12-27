// gdd:E75 — The two pieces of ComoSeUsa that every view shares, as they are drawn: the card over what the author points at, and the
// line that explains a view the first time.
import assert from 'node:assert/strict';
import { writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { inMaps, openAroundMap } from '../support/maps.mjs';
import { matchesBoard } from '../support/same-words.mjs';
import { eventually, page } from '../support/ui.mjs';
import { pointAt } from '../support/views.mjs';
import { FILES, WORK } from '../support/work-documents.mjs';

/** The faces and sizes of a card's three parts, and its box: what the card looks like, whatever it says. */
function measureCard(selector) {
  const card = document.querySelector(selector);
  const of = (element) => {
    const css = getComputedStyle(element);
    return [css.fontSize, css.fontWeight, css.fontFamily.split(',')[0].replaceAll('"', ''), css.color].join('|');
  };
  const box = getComputedStyle(card);
  return {
    box: [box.backgroundColor, box.borderTopLeftRadius, box.paddingTop, box.paddingLeft].join('|'),
    title: of(card.querySelector('b')),
    body: of(card.querySelector('p')),
    foot: of(card.querySelector('footer')),
  };
}

test('E75 · the card over a thing and the line of a first visit are drawn as ComoSeUsa draws them', async () => {
  const renderer = await artboardRenderer();
  try {
    const board = await renderer.render('ComoSeUsa');
    await board.page.evaluate(() => [...document.querySelectorAll('.gi-cell')]
      .find((cell) => cell.firstElementChild.textContent.trim() === 'Pasar por encima, para entender').setAttribute('data-chosen', ''));
    const drawn = await board.page.evaluate(measureCard, '[data-chosen] .vv-tip');
    await inMaps(async (browser) => {
      await sizeViewport(browser, 1440, 900);
      await openAroundMap(browser);
      // With the panel open the panel says it; the card is for when it is folded.
      await page(browser, 'click', 'Ocultar el panel (⌥⌘0)', 'titleBar');
      await pointAt(browser, 'vv-map .vv-node button', 'Nora Vance');
      const app = await browser.execute(measureCard, '.vv-tip-card');
      assert.deepEqual(app, drawn, 'the card over what is pointed at');
      await page(browser, 'click', 'Escaleta', 'navigator');
      await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-how-to .help'))), Boolean, { message: 'the line of a first visit' });
      await matchesBoard(browser, renderer, 'ComoSeUsa', { cell: 'Cómo se lee', within: 'vv-how-to .help', least: 1 });
    }, { appearance: 'light' }, (space) => {
      for (const [file, text] of Object.entries(FILES)) writeFileSync(path.join(space, WORK, file), text);
    });
  } finally {
    await renderer.close();
  }
});
