// gdd:metrics-6
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { metricsFixture, openHealth, openMetrics } from '../support/metrics.mjs';
import { eventually, page } from '../support/ui.mjs';

function measure() {
  const main = document.querySelector('vv-metrics-pane main') ?? document.querySelector('main');
  const table = main.querySelector('[role=table]');
  const tab = main.querySelector('[aria-current=page]');
  const row = table.querySelector('[role=row]:nth-child(2)');
  const heading = main.querySelector('h1');
  const props = (element, ...names) => names.map((name) => getComputedStyle(element)[name]).join('|');
  return {
    main: props(main, 'height', 'padding', 'backgroundColor', 'borderTopColor'),
    heading: props(heading, 'fontSize', 'lineHeight', 'fontWeight', 'color'),
    tab: props(tab, 'padding', 'borderRadius', 'fontSize', 'backgroundColor', 'color', 'boxShadow'),
    table: props(table, 'borderRadius', 'borderColor', 'backgroundColor'),
    row: props(row, 'padding', 'columnGap', 'fontSize', 'lineHeight', 'borderTopColor'),
  };
}

function measureHealth() {
  const panel = document.querySelector('footer [role=region]') ??
    [...document.querySelectorAll('.vv-pop')].find((item) => item.textContent.includes('Salud del árbol'));
  const box = getComputedStyle(panel);
  // The first child is the title of the popover; the rows of what to put right come after it.
  const row = getComputedStyle(panel.children[1]);
  return {
    frame: [box.width, box.padding, box.borderRadius, box.backgroundColor, box.boxShadow].join('|'),
    row: [row.gap, row.padding, row.fontSize, row.lineHeight].join('|'),
  };
}

function compare(actual, expected, what) {
  const differences = new Differences(what);
  for (const [key, value] of Object.entries(expected)) differences.equal(key, actual[key], value);
  differences.assertNone();
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  test(`metrics-6 · metrics and health match the artboards in ${appearance}`, async (t) => {
    const renderer = await artboardRenderer();
    t.after(() => renderer.close());
    const drawings = [];
    for (const suffix of ['Metricas', 'MetricasOficio']) {
      const board = await renderer.render(prefix + suffix);
      drawings.push(await board.page.evaluate(measure));
    }
    const states = await renderer.render(prefix + 'EstadosEditor');
    const health = await states.page.evaluate(measureHealth);
    // The health popover opens only when something asks to be put right, so the space carries a few real problems.
    const { browser } = await metricsFixture(t, { appearance, problems: true });
    await sizeViewport(browser, 1440, 900);
    await openMetrics(browser);
    await eventually(() => browser.execute(() => !!document.querySelector('main [role=row]:nth-child(2)')), Boolean);
    compare(await browser.execute(measure), drawings[0], 'Root metrics');
    await page(browser, 'click', 'Oficio', null);
    await eventually(() => browser.execute(() => !!document.querySelector('main [aria-label="Oficio por parte"] [role=row]:nth-child(2)')), Boolean);
    compare(await browser.execute(measure), drawings[1], 'Craft metrics');
    await openHealth(browser);
    compare(await browser.execute(measureHealth), health, 'Project health');
  });
}
