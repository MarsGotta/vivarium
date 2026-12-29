// «Vistas» in the Árbol (E161, E167, E168): a view shows when there is something to show, the first one that appears is said
// once, and each work remembers whether the line stands open.
import assert from 'node:assert/strict';
import { mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { closeWork, eventually, openVistas, openWork, page } from '../support/ui.mjs';

async function inWork(additions, prepare, run) {
  const space = makeSpace({ additions });
  prepare?.(path.join(space, 'tidewater'));
  const app = await launchApp(space);
  try {
    await openWork(app.browser);
    await run(app.browser, path.join(space, 'tidewater'), space);
  } finally {
    await app.close();
    removeSpace(space);
  }
}

function write(work, file, text) {
  mkdirSync(path.dirname(path.join(work, file)), { recursive: true });
  writeFileSync(path.join(work, file), text);
}

/** The line «Vistas» and the rows under it, as the lateral shows them now. */
const vistas = (browser) => browser.execute(() => {
  const line = document.querySelector('nav [data-vistas]');
  return {
    count: line?.querySelector('.vv-count')?.textContent.trim() ?? null,
    open: line?.getAttribute('aria-expanded') === 'true',
    rows: [...document.querySelectorAll('nav vv-navigator-vistas [data-view]')].map((row) => row.querySelector('span').textContent.trim()),
    elsewhere: [...document.querySelectorAll('nav .scroll [data-view]')].length,
  };
});

const SOWING = '---\ntype: Root\ntitle: Glicinia\nx-vivarium-properties:\n  - name: Poda\n    holds: moment\n    values:\n      - value: en otoño\n---\n';
const toast = (browser) => browser.execute(() => [...document.querySelectorAll('ki-toast')].map((item) => item.textContent.replace(/\s+/g, ' ').trim()));

test('E167 · the Árbol holds the four views of a work in installments, and neither Raíces nor the Cuaderno repeat them', () =>
  inWork([['roots', 'tidewater/roots']], (work) => {
    write(work, 'roots/glicinia.md', SOWING);
    write(work, 'canon/s1e1.md', '---\ntype: canon\ntitle: S1E1\n---\n\n# S1E1\n');
  }, async (browser) => {
    await eventually(() => vistas(browser), (found) => found.count === '4', { message: 'the line with its four views' });
    await openVistas(browser);
    assert.deepEqual((await vistas(browser)).rows, ['Cronología', 'Descubrimientos', 'Canon', 'Calendario']);
    for (const mode of ['Raíces', 'Cuaderno']) {
      await page(browser, 'click', mode, 'navigator');
      assert.equal((await vistas(browser)).elsewhere, 0, `${mode} lists no view`);
    }
  }));

test('E161 · a view appears when there is something to show, and one notice says it once, with «Verla»', () =>
  inWork([], null, async (browser, work) => {
    await eventually(() => vistas(browser), (found) => found.count === '1', { message: 'only the calendar of a work in installments' });
    write(work, 'roots/glicinia.md', SOWING);
    await page(browser, 'click', 'Raíces', 'navigator');
    await page(browser, 'click', 'Ramas', 'navigator');
    await eventually(() => vistas(browser), (found) => found.count === '2', { message: 'Cronología in Vistas' });
    await eventually(() => toast(browser), (shown) => shown.some((text) => text.startsWith('Ya tienes Cronología: «Glicinia» tiene fecha')), { message: 'the notice' });
    await page(browser, 'click', 'Verla');
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-timeline')?.getClientRects().length)), Boolean, { message: 'Cronología in the centre' });
  }));

test('E168 · opening Vistas changes nothing in the centre; folded, only the view on screen stays; the work remembers it', () =>
  inWork([['roots', 'tidewater/roots']], null, async (browser) => {
    await eventually(() => vistas(browser), (found) => found.count === '2', { message: 'Descubrimientos and Calendario' });
    const before = await page(browser, 'editor');
    assert.deepEqual((await vistas(browser)).rows, [], 'folded at first');
    await page(browser, 'click', 'Vistas', 'navigator');
    await eventually(() => vistas(browser), (found) => found.rows.length === 2, { message: 'the views under the line' });
    assert.equal((await page(browser, 'editor')).title, before.title, 'the centre is as it was');
    await page(browser, 'click', 'Descubrimientos', 'navigator');
    await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-who-knows')?.getClientRects().length)), Boolean, { message: 'Descubrimientos' });
    await page(browser, 'click', 'Vistas', 'navigator');
    await eventually(() => vistas(browser), (found) => !found.open && found.rows.join() === 'Descubrimientos', { message: 'only the view on screen' });
    await page(browser, 'click', 'Vistas', 'navigator');
    await eventually(() => vistas(browser), (found) => found.open && found.rows.length === 2, { message: 'open again' });
    await closeWork(browser);
    await openWork(browser);
    await eventually(() => vistas(browser), (found) => found.open && found.rows.length === 2, { message: 'the work remembers it' });
  }));
