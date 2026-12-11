// gdd:maps-6
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { inMaps, openMap } from '../support/maps.mjs';
import { eventually, page } from '../support/ui.mjs';

function measure() {
  const main = document.querySelector('vv-map main') ?? document.querySelector('main');
  const controls = main.querySelector('ki-button-group').closest('.vv-pop');
  const zoom = main.querySelector('[aria-label="Zoom"]');
  const badge = main.querySelector('.vv-node button, button.vv-node');
  const label = main.querySelector('.vv-edge-label');
  const card = [...main.querySelectorAll('.vv-pop')].find((panel) => panel.querySelector('.vv-eyebrow'));
  const m = main.getBoundingClientRect();
  const c = controls.getBoundingClientRect();
  const z = zoom.getBoundingClientRect();
  return {
    height: m.height, width: m.width, top: m.top,
    paper: getComputedStyle(main).backgroundColor, grid: getComputedStyle(main).backgroundImage,
    spacing: getComputedStyle(main).backgroundSize,
    controlsLeft: c.left - m.left, controlsTop: c.top - m.top, controlsWidth: c.width,
    controlsPadding: getComputedStyle(controls).padding, surface: getComputedStyle(controls).backgroundColor,
    zoomRight: m.right - z.right, zoomBottom: m.bottom - z.bottom,
    zoomRadius: getComputedStyle(zoom).borderRadius,
    nodeHeight: badge.getBoundingClientRect().height, nodeRadius: getComputedStyle(badge).borderRadius,
    nodeSize: getComputedStyle(badge).fontSize, labelSize: getComputedStyle(label).fontSize,
    labelBackground: getComputedStyle(label).backgroundColor,
    ...Object.fromEntries([...main.querySelectorAll('.vv-node button, button.vv-node')].flatMap((node) => {
      const box = node.closest('.vv-node').getBoundingClientRect();
      const name = node.textContent.trim();
      return [[`${name} x`, box.left + box.width / 2 - m.left], [`${name} y`, box.top + box.height / 2 - m.top]];
    })),
    ...(card && {
      detailRight: m.right - card.getBoundingClientRect().right,
      detailTop: card.getBoundingClientRect().top - m.top,
      detailWidth: card.getBoundingClientRect().width,
      detailPadding: getComputedStyle(card).padding,
      detailTitleSize: getComputedStyle(card.querySelector('.vv-eyebrow + span')).fontSize,
    }),
  };
}

function compare(app, drawing, description) {
  const differences = new Differences(description);
  for (const [name, expected] of Object.entries(drawing)) {
    if (typeof expected === 'number') differences.near(name, app[name], expected, 1);
    else differences.equal(name, app[name], expected);
  }
  differences.assertNone();
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`maps-6 · both maps match the drawn regions, controls and graph styles in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    try {
      const general = await renderer.render(`${prefix}Mapa`);
      const chapter = await renderer.render(`${prefix}MapaCapitulo`);
      const drawnGeneral = await general.page.evaluate(measure);
      const drawnChapter = await chapter.page.evaluate(measure);
      await inMaps(async (browser) => {
        await sizeViewport(browser, 1440, 900);
        await openMap(browser);
        compare(await browser.execute(measure), drawnGeneral, 'General map');
        await page(browser, 'click', 'Capítulo 5', 'editor');
        await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map .vv-knows'))), Boolean, { message: 'the chapter map knowledge cards' });
        compare(await browser.execute(measure), drawnChapter, 'Chapter map');
      }, { appearance });
    } finally {
      await renderer.close();
    }
  });
}
