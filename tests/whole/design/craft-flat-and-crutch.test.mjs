// gdd:craft-flat-1, craft-crutch-1 — the cards «Tramos planos» and «Tus muletillas» measure as
// design/canvas/MetricasOficio.dc.html (light) and OscuroMetricasOficio.dc.html (dark) draw them, at 1440×900:
// each card's box and surface, its eyebrow, its line and its note.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { languageApp, languageSpace } from '../support/language.mjs';
import { openMetrics } from '../support/metrics.mjs';
import { eventually, openWork } from '../support/ui.mjs';

const VARIED = 'Corre. La marea subió muy deprisa sobre el muelle viejo y nadie lo vio llegar. Sí.';
const FLAT = ['Iris cruzó la puerta.', 'Nora cerró la ventana.', 'Theo guardó las cartas.', 'Mara abrió el cajón.',
  'Iris miró el cordel.', 'Nora dejó la lámpara.', 'Theo subió la escalera.'].join(' ');

function measureCards() {
  const wanted = ['Tramos planos', 'Tus muletillas'];
  const eyebrows = [...document.querySelectorAll('.vv-eyebrow')].filter((item) => wanted.includes(item.textContent.trim()));
  return eyebrows.map((eyebrow) => {
    const card = eyebrow.closest('section, div[style*="border-radius: 12px"]') ?? eyebrow.parentElement;
    const grid = card.parentElement.getBoundingClientRect();
    const frame = card.getBoundingClientRect();
    const look = getComputedStyle(card);
    // A component's own element takes no box (display: contents): its children are the card's lines.
    const lines = (element) => [...element.children].flatMap((child) => getComputedStyle(child).display === 'contents' ? lines(child) : [child]);
    const kids = lines(card).map((child) => {
      const box = child.getBoundingClientRect();
      const text = getComputedStyle(child);
      return [box.top - frame.top, box.height, text.fontSize, text.fontWeight, text.lineHeight, text.color];
    });
    return {
      title: eyebrow.textContent.trim(),
      frame: [frame.left - grid.left, frame.width, frame.height],
      surface: [look.backgroundColor, look.borderTopColor, look.borderTopWidth, look.borderRadius, look.padding, look.gap],
      eyebrow: [getComputedStyle(eyebrow).fontSize, getComputedStyle(eyebrow).letterSpacing, getComputedStyle(eyebrow).color],
      kids: kids.slice(1),
    };
  });
}

for (const [appearance, artboard] of [['light', 'MetricasOficio'], ['dark', 'OscuroMetricasOficio']]) {
  test(`craft-crutch-1 · the craft cards match ${artboard}.dc.html in the ${appearance} appearance`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const drawing = (await renderer.render(artboard)).page;
    await sleep(300);
    const space = languageSpace(t, `${VARIED}\n\n${FLAT}\n\n${VARIED}\n`, {
      extra: [['.vivarium/space.json', JSON.stringify({ craft: { crutchWords: ['mirar', 'todavía', 'de repente'] } })]],
    });
    const { browser } = await languageApp(t, space, { appearance });
    await sizeViewport(browser, 1440, 900);
    await openWork(browser);
    await openMetrics(browser, true);
    await eventually(() => browser.execute('return document.fonts.status'), (status) => status === 'loaded', { message: 'fonts' });
    await eventually(() => browser.execute(measureCards), (cards) => cards.length === 2 && cards[0].kids[0][1] > 0, { message: 'both cards' });
    await sleep(300);
    const shown = await browser.execute(measureCards);
    const drawn = await drawing.evaluate(measureCards);
    assert.equal(shown.length, 2);
    for (const [index, card] of shown.entries()) {
      assert.equal(card.title, drawn[index].title);
      // The frame's grid splits the centre into fractional widths (359.66 against 359.45 points): within a point is as drawn.
      card.frame.forEach((value, at) => assert.ok(Math.abs(value - drawn[index].frame[at]) <= 1, `${card.title}: where the card sits and its size, ${JSON.stringify(card.frame)} against ${JSON.stringify(drawn[index].frame)}`));
      assert.deepEqual(card.surface, drawn[index].surface, `${card.title}: its surface`);
      assert.deepEqual(card.eyebrow, drawn[index].eyebrow, `${card.title}: its eyebrow`);
      assert.deepEqual(card.kids, drawn[index].kids, `${card.title}: its lines`);
    }
  });
}
