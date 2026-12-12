// gdd:charfunc-11 setups-4 — No artboard draws the cards of the story's checks or the strip of a root, so they are held to the
// system the canvas draws for the cards of Comprobar: the same surface, line, radius, padding and type as the «Ris» card of
// Comprobar.dc.html and OscuroComprobar.dc.html, in light and dark, and every text in them keeps the 4.5:1 contrast.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { artboardRenderer } from '../support/artboard.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { openPart2, pressComprobar } from '../support/publish.mjs';
import { inFunction, waitForStoryCards } from '../support/story-function.mjs';
import { eventually, page } from '../support/ui.mjs';

// Each measure runs in the page, so each carries what it needs.
function drawnCard() {
  const label = [...document.querySelectorAll('span')].find((item) => item.textContent.includes('parece el nombre de una raíz'));
  const card = label.parentElement;
  const look = getComputedStyle(card);
  const type = getComputedStyle(label);
  return {
    surface: [look.backgroundColor, look.borderTopColor, look.borderTopWidth, look.borderRadius, look.padding, look.display, look.flexDirection],
    type: [type.fontSize, type.lineHeight, type.color, type.fontFamily.split(',')[0]],
  };
}

function ourCard() {
  const card = document.querySelector('vv-story-warnings .story-card');
  const text = card.querySelector('.story-text > span');
  const look = getComputedStyle(card);
  const type = getComputedStyle(text);
  return {
    surface: [look.backgroundColor, look.borderTopColor, look.borderTopWidth, look.borderRadius, look.padding, look.display, look.flexDirection],
    type: [type.fontSize, type.lineHeight, type.color, type.fontFamily.split(',')[0]],
  };
}

for (const [appearance, artboard] of [['light', 'Comprobar'], ['dark', 'OscuroComprobar']]) {
  test(`charfunc-11 · the cards of the story's checks use the surface and type of the canvas's cards in ${appearance}, and every text is readable`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const drawn = await (await renderer.render(artboard)).page.evaluate(drawnCard);
    await inFunction(async (browser) => {
      await sizeViewport(browser, 1440, 900);
      await openPart2(browser);
      await eventually(() => browser.execute('return document.fonts.status'), (status) => status === 'loaded', { message: 'fonts' });
      await pressComprobar(browser);
      await waitForStoryCards(browser, ['function', 'setups']);
      await sleep(300);
      const scheme = await browser.execute(() => matchMedia('(prefers-color-scheme: dark)').matches);
      assert.equal(scheme, appearance === 'dark', 'the web view is in the asked appearance');
      const ours = await browser.execute(ourCard);
      const differences = new Differences(`the story card in ${appearance}`);
      differences.equal('surface', JSON.stringify(ours.surface), JSON.stringify(drawn.surface));
      differences.equal('font size', ours.type[0], '13px');
      differences.equal('line height', ours.type[1], drawn.type[1]);
      differences.equal('font family', ours.type[3], drawn.type[3]);
      differences.assertNone();
      const [first] = await page(browser, 'shownWords', 'sidePanel').then((words) => words.filter((word) => word.startsWith('Qué mueve cada personaje')));
      await checkContrast(browser, 'the check panel', [first ?? 'Qué mueve cada personaje', 'Lo que se planta y lo que se cumple']);
    }, { appearance });
  });
}
