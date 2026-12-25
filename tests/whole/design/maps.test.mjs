// gdd:maps-6
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, rmSync } from 'node:fs';
import path from 'node:path';
import { sizeViewport } from '../support/design-page.mjs';
import { launchApp } from '../support/app.mjs';
import { inMaps, openAroundMap, openChapterMap } from '../support/maps.mjs';
import { chooseFromNodeMenu } from '../support/root-actions.mjs';
import { boards } from '../support/same-words.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, openWork, page, openView } from '../support/ui.mjs';

const sized = (appearance, work) => inMaps(async (browser) => {
  await sizeViewport(browser, 1440, 900);
  await work({ browser });
}, { appearance });

/** Picks the line of the map that says `label`, as the drawing has one picked, and waits for its detail. */
const pickLine = (label) => async ({ browser }) => {
  await openAroundMap(browser);
  await chooseFromNodeMenu(browser, 'Nora Vance', 'only');
  await eventually(() => browser.execute(() => document.querySelector('vv-map .vv-node button.centre')?.textContent.trim()), (centre) => centre === 'Nora Vance', { message: 'the map around Nora' });
  await browser.execute((label) => [...document.querySelectorAll('vv-map .vv-edge-label')].find((item) => item.textContent.trim() === label)
    .dispatchEvent(new MouseEvent('click', { bubbles: true })), label);
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map-edge aside'))), Boolean, { message: 'the detail of the picked line' });
};

const LINKED = 'the chip of an object the chapter names is drawn as an enlace here, and MapaCapitulo draws none';

const chapter = async ({ browser }) => {
  await openChapterMap(browser);
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-map .vv-knows'))), Boolean, { message: 'who knows what in the chapter' });
  await eventually(() => browser.execute(() => document.querySelectorAll('vv-map-chapter-knows li').length), (count) => count === 3, { message: 'what each one knows, in the panel' });
};

/** The paper of the drawing is dotted, on the drawing's grid. */
const dotted = async ({ browser }) => {
  const paper = await browser.execute(() => {
    const css = getComputedStyle(document.querySelector('vv-map .map'));
    return [css.backgroundImage.startsWith('radial-gradient'), css.backgroundSize];
  });
  assert.deepEqual(paper, [true, '20px 20px'], 'the dotted paper of Mapa');
};

boards('maps-6 · the map around a root and the map of a chapter', sized, [
  { go: pickLine('la marea entre ellas'), board: 'Mapa', within: 'main', drawnWithin: 'main', least: 9, ignoring: ['family'],
    but: { Lugares: 'no place is drawn around this root, so its chip is off',
      NV: 'the initials of a node are a pseudo-element, which the reading cannot see' } },
  { go: dotted },
  { board: 'Mapa', within: 'vv-map-edge aside', drawnWithin: 'aside[aria-label="Detalle de la línea"]', least: 9, ignoring: ['family'] },
  { go: chapter, board: 'MapaCapitulo', within: 'main', drawnWithin: 'main', least: 8, ignoring: ['family'], but: { 'La campana': LINKED, Lugares: 'the chapter names no place here, so its chip is off',
    'Nora Vance': 'MapaCapitulo draws the chapter\'s narrator large in the middle; the app\'s chapter map has no centre' } },
  { board: 'MapaCapitulo', within: 'vv-map-chapter-knows aside', drawnWithin: 'aside[aria-label="Qué sabe cada una"]', least: 5, ignoring: ['family'] },
]);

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
    // A work with parts and no roots has nobody to draw: the state of EstadosRaiz, never a grid with no rows.
    await openView(browser, 'Métricas');
    const nobody = await state('vv-metrics-story ki-empty-state');
    assert.equal(nobody.heading, 'Aún no hay nada que contar');
    assert.equal(nobody.text, 'Las métricas cuentan menciones de raíces en las ramas. Aparecen cuando haya ambas.');
    assert.ok(nobody.icon, 'the notice draws its icon');
    assert.equal(await browser.execute(() => document.querySelectorAll('vv-metrics-story :is(vv-metrics-grid, vv-metrics-side)').length), 0, 'no empty grid under it');
    await app.close();
    for (const file of readdirSync(path.join(space, 'tidewater/branches'), { recursive: true })) {
      if (/part-\d+\.md$/.test(file)) rmSync(path.join(space, 'tidewater/branches', file));
    }
    app = await launchApp(space, {});
    await openWork(app.browser);
    await openView(app.browser, 'Métricas');
    const { browser: again } = app;
    const metrics = await eventually(() => again.execute(() => {
      const empty = document.querySelector('vv-metrics-pane .nothing');
      return empty && { icon: Boolean(empty.querySelector('ki-icon')), heading: empty.querySelector('h1')?.textContent.trim(), text: empty.textContent };
    }), Boolean, { message: 'the empty metrics' });
    // MetricasEstados «Aún no hay partes», the newer board of this state, gives it its words.
    assert.equal(metrics.heading, 'Aquí verás quién sale y cuándo');
    assert.match(metrics.text, /Aparece solo en cuanto escribas/);
    assert.ok(metrics.icon, 'the metrics empty state draws its icon');
  } finally {
    try {
      await app?.close();
    } finally {
      removeSpace(space);
    }
  }
});
