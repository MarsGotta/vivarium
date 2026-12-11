// gdd:timeline-8 — No artboard draws Cronología, so it is held to the system the canvas draws for the map: the same paper, the same
// node surface and radius, the same card and the same type, read from the Mapa and OscuroMapa artboards, in light and dark,
// and every text in it keeps the 4.5:1 contrast.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { checkContrast } from '../support/contrast.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { detail, eventNames, inTimeline, openTimeline, pick } from '../support/timeline.mjs';
import { eventually } from '../support/ui.mjs';

function measureSystem() {
  const own = (element) => getComputedStyle(element);
  const main = document.querySelector('vv-timeline main') ?? document.querySelector('main');
  // The artboard draws the selected node with an inline ring; the chip measured is one that is not selected.
  const chip = [...main.querySelectorAll('.vv-event button, .vv-node button, button.vv-node')].find((item) => own(item).boxShadow === 'none');
  const card = [...main.querySelectorAll('.vv-pop')].find((panel) => panel.querySelector('.vv-eyebrow'));
  const title = card?.querySelector('.vv-eyebrow + span');
  const m = own(main);
  const c = own(chip);
  return {
    paper: m.backgroundColor,
    topLine: `${m.borderTopWidth} ${m.borderTopStyle} ${m.borderTopColor}`,
    chipSurface: c.backgroundColor,
    chipRadius: c.borderTopLeftRadius,
    chipLine: `${c.borderTopWidth} ${c.borderTopStyle} ${c.borderTopColor}`,
    chipFont: c.fontFamily.split(',')[0],
    chipSize: c.fontSize,
    ...(card && {
      cardSurface: own(card).backgroundColor,
      cardRadius: own(card).borderTopLeftRadius,
      cardShadow: own(card).boxShadow,
      cardPadding: own(card).padding,
      cardWidth: card.getBoundingClientRect().width,
      titleFont: own(title).fontFamily.split(',')[0],
      titleSize: own(title).fontSize,
      titleLine: own(title).lineHeight,
      titleWeight: own(title).fontWeight,
    }),
  };
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`timeline-8 · Cronología uses the canvas's paper, nodes, card and type in ${appearance}, and every text is readable`, async () => {
    const renderer = await artboardRenderer();
    try {
      const drawn = await (await renderer.render(`${prefix}Mapa`)).page.evaluate(measureSystem);
      await inTimeline(async (browser) => {
        await sizeViewport(browser, 1440, 900);
        await openTimeline(browser);
        await pick(browser, 'La tormenta');
        await eventually(() => detail(browser), Boolean, { message: 'the event card' });
        const scheme = await browser.execute(() => matchMedia('(prefers-color-scheme: dark)').matches);
        assert.equal(scheme, appearance === 'dark', 'the web view is in the asked appearance');
        const app = await browser.execute(measureSystem);
        const differences = new Differences(`Cronología in ${appearance}`);
        for (const [name, expected] of Object.entries(drawn)) {
          if (name === 'cardWidth') differences.near(name, app[name], expected, 1);
          else differences.equal(name, app[name], expected);
        }
        differences.assertNone();
        assert.deepEqual(await eventNames(browser), ['El naufragio', 'La tormenta', 'La verbena', 'La disputa']);
        await checkContrast(browser, 'Cronología', ['En la historia', 'En el relato', 'Hilos', 'El naufragio', 'La tormenta', 'Cuándo: invierno del año 2']);
      }, { appearance });
    } finally {
      await renderer.close();
    }
  });
}
