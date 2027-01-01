// gdd:scene-timeline-8 (@assumed, owner decision of 2026-12-12) — No artboard draws the scenes' warnings or lanes, so they are held
// to the system the canvas draws beside them, in light and dark: the card of Comprobar has the surface, border, radius,
// padding, gap and type of the name card Comprobar.dc.html draws, and the scene chip of Cronología has the radius and the type of
// the chips of Cronologia.dc.html (redrawn on 24 December 2026); every text in both keeps 4.5:1.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { artboardRenderer } from '../support/artboard.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { checked, storyApp, storySpace } from '../support/scene-story.mjs';
import { eventually, page, openView } from '../support/ui.mjs';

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

/** How far each card of the check stands from what is over it: the last of its rows or its buttons, or another card. */
function measureCards() {
  const over = [...document.querySelectorAll('vv-review-now section > div')].at(-1);
  const boxes = [over, ...document.querySelectorAll('vv-review-now :is(.card, .story-card)')].map((item) => item.getBoundingClientRect());
  return boxes.slice(1).map((box, at) => Math.round(box.top - boxes[at].bottom));
}

// Cronologia.dc.html draws no scene lane: its chips are the round ones of the timeline, which the scene chips are held to.
function measureChip() {
  const look = getComputedStyle(document.querySelector('.vv-chip'));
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
        apart: Math.round(card.getBoundingClientRect().top - card.previousElementSibling.getBoundingClientRect().bottom),
      };
    });
    const space = storySpace(t);
    const { browser } = await storyApp(t, space, { appearance });
    await sizeViewport(browser, 1440, 900);
    await eventually(() => browser.execute('return document.fonts.status'), (status) => status === 'loaded', { message: 'fonts' });
    await checked(browser);
    await sleep(500);
    const { apart, ...look } = own;
    assert.deepEqual(await browser.execute(measureCard, 'vv-story-warning-card .card'), look);
    const between = await browser.execute(measureCards);
    assert.ok(between.length > 1, JSON.stringify(between));
    assert.deepEqual([...new Set(between)], [apart], 'no card touches what stands over it');
    await checkContrast(browser, 'Comprobar', ['Cronología', 'Iris esperaba desde la tarde.', 'Qué hacer.']);
  });

  test(`scene-timeline-8 · the scene chips of Cronología use the canvas's radius and type in ${appearance}, readable`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const drawn = await (await renderer.render(`${prefix}Cronologia`)).page.evaluate(measureChip);
    const space = storySpace(t);
    const { browser } = await storyApp(t, space, { appearance });
    await sizeViewport(browser, 1440, 900);
    await openView(browser, 'Cronología');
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
