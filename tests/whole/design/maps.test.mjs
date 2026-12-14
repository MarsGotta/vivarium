// gdd:maps-6
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import assert from 'node:assert/strict';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { launchApp } from '../support/app.mjs';
import { openMetrics } from '../support/metrics.mjs';
import { inMaps, openChapterMap, openMap } from '../support/maps.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, openWork, page, openView } from '../support/ui.mjs';

function measure() {
  const main = document.querySelector('vv-map main') ?? document.querySelector('main');
  const seg = main.querySelector('.vv-seg');
  const chip = main.querySelector('.vv-chip');
  const zoom = main.querySelector('[aria-label="Zoom"]');
  const badge = main.querySelector('.vv-node button, button.vv-node');
  const label = main.querySelector('.vv-edge-label');
  // The shell's panel holds what is chosen on the map: the app's own, or the one the drawing makes.
  const panel = document.querySelector('aside.panel') ?? document.querySelector('aside[aria-label="Panel"]');
  const card = panel?.querySelector('.vv-eyebrow') ? panel.querySelector('.map-detail') ?? panel : null;
  const m = main.getBoundingClientRect();
  const s = seg.getBoundingClientRect();
  const z = zoom.getBoundingClientRect();
  return {
    paper: getComputedStyle(main.querySelector('.map') ?? main.querySelector('div[style*="radial-gradient"]')).backgroundColor,
    grid: getComputedStyle(main.querySelector('.map') ?? main.querySelector('div[style*="radial-gradient"]')).backgroundImage,
    segHeight: s.height, segWidth: s.width, segRadius: getComputedStyle(seg).borderRadius, segBackground: getComputedStyle(seg).backgroundColor,
    pressed: getComputedStyle(seg.querySelector('[aria-pressed="true"]')).backgroundColor,
    ...(chip && { chipHeight: chip.getBoundingClientRect().height, chipRadius: getComputedStyle(chip).borderRadius, chipSize: getComputedStyle(chip).fontSize }),
    zoomRight: m.right - z.right, zoomRadius: getComputedStyle(zoom).borderRadius,
    nodeHeight: badge.getBoundingClientRect().height, nodeRadius: getComputedStyle(badge).borderRadius,
    nodeSize: getComputedStyle(badge).fontSize, labelSize: getComputedStyle(label).fontSize,
    labelBackground: getComputedStyle(label).backgroundColor,
    ...Object.fromEntries([...main.querySelectorAll('.vv-node button, button.vv-node')].flatMap((node) => {
      const box = node.closest('.vv-node').getBoundingClientRect();
      const name = node.textContent.trim();
      return [[`${name} x`, box.left + box.width / 2 - m.left], [`${name} y`, box.top + box.height / 2 - m.top]];
    })),
    ...(card && {
      panelWidth: Math.round(panel.getBoundingClientRect().width),
      panelBackground: getComputedStyle(panel).backgroundColor,
      detailPadding: getComputedStyle(card).padding,
      detailTitleSize: getComputedStyle(card.querySelector('.vv-eyebrow').parentElement.nextElementSibling).fontSize,
    }),
  };
}

/**
 * The nodes are compared by where they stand from one another: the map now opens in the centre, beside the lateral, and the
 * graph is laid out around the middle of that room, which is not the middle of the window the drawing was made for.
 */
function relativeToFirst(measures) {
  const first = 'Nora Vance x';
  const base = first in measures && { x: measures[first], y: measures[first.replace(/ x$/, ' y')] };
  if (!base) return measures;
  return Object.fromEntries(Object.entries(measures).map(([name, value]) => (
    name.endsWith(' x') ? [name, value - base.x] : name.endsWith(' y') ? [name, value - base.y] : [name, value])));
}

function compare(app, drawing, description) {
  const differences = new Differences(description);
  const [got, wanted] = [relativeToFirst(app), relativeToFirst(drawing)];
  for (const [name, expected] of Object.entries(wanted)) {
    if (typeof expected === 'number') differences.near(name, got[name], expected, 1);
    else differences.equal(name, got[name], expected);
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
        // The card opens when the author picks a root; the drawing shows one picked.
        await browser.execute(() => document.querySelector('vv-map .vv-node button').dispatchEvent(new PointerEvent('pointerenter')));
        await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map-detail .detail'))), Boolean, { message: 'the detail of the picked root, in the panel' });
        compare(await browser.execute(measure), drawnGeneral, 'General map');
        await openChapterMap(browser);
        await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map .vv-knows'))), Boolean, { message: 'the chapter map knowledge cards' });
        compare(await browser.execute(measure), drawnChapter, 'Chapter map');
      }, { appearance });
    } finally {
      await renderer.close();
    }
  });
}

// EstadosRaiz draws a work without roots as a composed empty state (icon, serif title, explanation), in the map and in the metrics.
test('maps-6 · a work without roots shows the drawn empty states in the map and in the metrics', async () => {
  const space = makeSpace();
  let app;
  try {
    app = await launchApp(space, {});
    const { browser } = app;
    await openWork(browser);
    await openView(browser, 'Mapa');
    const state = (selector) => eventually(() => browser.execute((selector) => {
      const empty = document.querySelector(selector);
      if (!empty) return null;
      return { icon: Boolean(empty.iconName ?? empty.getAttribute('icon-name')), heading: empty.heading ?? empty.getAttribute('heading'), text: empty.textContent.trim() };
    }, selector), Boolean, { message: `the empty state ${selector}` });
    const map = await state('vv-map ki-empty-state');
    assert.equal(map.heading, 'El mapa está vacío');
    assert.match(map.text, /Las raíces aparecen aquí/);
    assert.ok(map.icon, 'the map empty state draws its icon');
    await openMetrics(browser);
    const metrics = await state('vv-metrics-pane ki-empty-state');
    assert.equal(metrics.heading, 'Aún no hay nada que contar');
    assert.match(metrics.text, /Las métricas cuentan menciones/);
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
});
