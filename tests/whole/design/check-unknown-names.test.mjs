// gdd:unknown-names-1 — the «Ris» card of Comprobar measures as design/canvas/Comprobar.dc.html (light) and
// OscuroComprobar.dc.html (dark) draw it, at 1440×900: its box, surface, type, and its three buttons.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { languageApp, languageSpace, openPart } from '../support/language.mjs';
import { pressReview, waitForResult } from '../support/norm.mjs';
import { eventually } from '../support/ui.mjs';

function measureCard() {
  const label = [...document.querySelectorAll('span')].find((item) => item.textContent.includes('parece el nombre de una raíz'));
  const card = label.parentElement;
  const frame = card.getBoundingClientRect();
  // What stands over the card: in the app, the last row of what the check says or its buttons.
  const over = [...document.querySelectorAll('vv-review-now section > div')].at(-1) ?? card.previousElementSibling;
  const look = getComputedStyle(card);
  const text = getComputedStyle(label);
  const strong = label.querySelector('strong');
  const buttons = [...card.querySelectorAll('ki-button')].map((button) => {
    const box = button.getBoundingClientRect();
    return [button.textContent.trim(), button.getAttribute('variant'), button.getAttribute('size'),
      box.left - frame.left, box.top - frame.top, box.width, box.height];
  });
  return {
    size: [frame.width, frame.height],
    apart: frame.top - over.getBoundingClientRect().bottom,
    surface: [look.backgroundColor, look.borderTopColor, look.borderTopWidth, look.borderRadius, look.padding, look.gap, look.display, look.flexDirection],
    text: [label.textContent.replace(/\s+/g, ' ').trim(), text.fontSize, text.lineHeight, text.color, getComputedStyle(strong).fontWeight,
      label.getBoundingClientRect().top - frame.top, label.getBoundingClientRect().left - frame.left],
    buttons,
  };
}

for (const [appearance, artboard] of [['light', 'Comprobar'], ['dark', 'OscuroComprobar']]) {
  test(`unknown-names-1 · the name card matches ${artboard}.dc.html in the ${appearance} appearance`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const drawing = (await renderer.render(artboard)).page;
    await sleep(300);
    const space = languageSpace(t, '—Me quedo, Ris.\n\nIris sonrió.\n');
    const { browser } = await languageApp(t, space, { appearance });
    await sizeViewport(browser, 1440, 900);
    await openPart(browser, 'Ris');
    await eventually(() => browser.execute('return document.fonts.status'), (status) => status === 'loaded', { message: 'fonts' });
    await pressReview(browser);
    await waitForResult(browser);
    await eventually(() => browser.execute(() => document.querySelectorAll('vv-unknown-name-card').length), (count) => count === 1);
    await sleep(500);
    assert.deepEqual(await browser.execute(measureCard), await drawing.evaluate(measureCard));
  });
}
