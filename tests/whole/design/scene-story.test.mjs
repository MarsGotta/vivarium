// gdd:scene-timeline-8 (@assumed, owner decision of 2026-12-12) — No artboard draws the scenes' warnings or lanes, so they are held
// to the system the canvas draws beside them, in light and dark: the card of Comprobar has the surface, border, radius,
// padding, gap and type of the name card Comprobar.dc.html draws, and the scene chip of Cronología has the radius and the type of
// the node chips of Mapa.dc.html; every text in both keeps 4.5:1.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { artboardRenderer } from '../support/artboard.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { checked, storyApp, storySpace } from '../support/scene-story.mjs';
import { eventually, page } from '../support/ui.mjs';

function measureCard(selector) {
  const card = document.querySelector(selector);
  const look = getComputedStyle(card);
  const text = [...card.querySelectorAll('span')].find((item) => !item.classList.contains('vv-meta'));
  const type = getComputedStyle(text);
  return {
    surface: [look.backgroundColor, look.borderTopColor, look.borderTopWidth, look.borderRadius, look.padding, look.gap, look.display, look.flexDirection],
    text: [type.fontSize, type.lineHeight, type.color, type.fontFamily.split(',')[0]],
  };
}

function measureChip() {
  const chip = [...document.querySelectorAll('main .vv-node button, main button.vv-node, main .vv-event button')].find((item) => getComputedStyle(item).boxShadow === 'none')
    ?? document.querySelector('.vv-scene-chip button');
  const look = getComputedStyle(chip);
  return { radius: look.borderTopLeftRadius, family: look.fontFamily.split(',')[0] };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`scene-timeline-8 · the scene warning card matches the canvas's name card in ${appearance}`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const drawing = (await renderer.render(`${prefix}Comprobar`)).page;
    await sleep(300);
    const own = await drawing.evaluate(() => {
      const label = [...document.querySelectorAll('span')].find((item) => item.textContent.includes('parece el nombre de una raíz'));
      label.parentElement.setAttribute('data-measure', '');
      const card = label.parentElement;
      const look = getComputedStyle(card);
      const type = getComputedStyle(label);
      return {
        surface: [look.backgroundColor, look.borderTopColor, look.borderTopWidth, look.borderRadius, look.padding, look.gap, look.display, look.flexDirection],
        text: [type.fontSize, type.lineHeight, type.color, type.fontFamily.split(',')[0]],
      };
    });
    const space = storySpace(t);
    const { browser } = await storyApp(t, space, { appearance });
    await sizeViewport(browser, 1440, 900);
    await eventually(() => browser.execute('return document.fonts.status'), (status) => status === 'loaded', { message: 'fonts' });
    await checked(browser);
    await sleep(500);
    assert.deepEqual(await browser.execute(measureCard, 'vv-story-warning-card .card'), own);
    await checkContrast(browser, 'Comprobar', ['Cronología', 'Iris esperaba desde la tarde.', 'Qué hacer.']);
  });

  test(`scene-timeline-8 · the scene chips of Cronología use the canvas's radius and type in ${appearance}, readable`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const drawn = await (await renderer.render(`${prefix}Mapa`)).page.evaluate(measureChip);
    const space = storySpace(t);
    const { browser } = await storyApp(t, space, { appearance });
    await sizeViewport(browser, 1440, 900);
    await page(browser, 'click', 'Cronología', 'titleBar');
    await eventually(() => browser.execute(() => document.querySelectorAll('vv-timeline .vv-scene-chip').length), (count) => count >= 4, { message: 'the chips' });
    await sleep(300);
    const chip = await browser.execute(() => {
      const look = getComputedStyle(document.querySelector('.vv-scene-chip button'));
      return { radius: look.borderTopLeftRadius, family: look.fontFamily.split(',')[0] };
    });
    assert.deepEqual(chip, drawn);
    await checkContrast(browser, 'Cronología', ['Escenas', '2026-11-16 20:30', 'El puerto']);
  });
}
