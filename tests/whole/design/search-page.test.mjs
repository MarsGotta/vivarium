// Buscar en toda la obra as its boards draw it (Buscar, BuscarMuchos, BuscarAbierto, BuscarDetalle, PropLateral), light and
// dark: the sizes, type and colors the boards give by token. Its boards are not among design/canvas, so their values are here.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { inSearch, key, manyParts, press, searchFor, until, write } from '../support/search.mjs';
import { eventually } from '../support/ui.mjs';

/** The computed `names` of the first element matching `selector`. */
const styles = (browser, selector, names) => browser.execute((selector, names) => {
  const element = document.querySelector(selector);
  if (!element) return null;
  const style = getComputedStyle(element);
  return Object.fromEntries(names.map((name) => [name, style.getPropertyValue(name)]));
}, selector, names);

/** A token as the window computes it. */
const token = (browser, value) => browser.execute((value) => {
  const probe = document.createElement('span');
  probe.style.color = value;
  document.querySelector('vv-search-page').append(probe);
  const color = getComputedStyle(probe).color;
  probe.remove();
  return color;
}, value);

async function has(browser, selector, expected) {
  assert.deepEqual(await styles(browser, selector, Object.keys(expected)), expected, selector);
}

for (const appearance of ['light', 'dark']) {
  test(`search · the page, its rows, the detail, the lateral's row and the strip as drawn (${appearance})`, async () => {
    await inSearch(async ({ browser }) => {
      await searchFor(browser, 'barca');
      await has(browser, 'vv-search-page h1', { 'font-size': '32px', 'line-height': '40px', 'font-weight': '500', 'margin-bottom': '16px' });
      await has(browser, 'vv-search-page .column', { 'max-width': '720px', 'padding-top': '32px', 'padding-left': '32px', 'padding-bottom': '60px' });
      await has(browser, 'vv-search-page .vv-find', { 'min-height': '48px', 'border-radius': '12px', 'font-size': '16px' });
      await has(browser, 'vv-search-page .chips', { 'column-gap': '6px', 'margin-top': '14px' });
      await has(browser, 'vv-search-page h2', { 'font-size': '13px', 'font-weight': '600', 'margin-top': '26px', 'margin-bottom': '4px', 'line-height': 'normal' });
      await has(browser, 'vv-search-page [data-result][data-on]', { 'border-radius': '12px', 'padding-top': '11px', 'padding-left': '14px', 'font-size': '13px', 'line-height': '20px' });
      await has(browser, 'vv-search-page .sentence', { 'font-size': '16px', 'line-height': '25px' });
      await has(browser, 'vv-search-page .vv-hit', { 'border-radius': '3px', 'font-weight': '600' });
      await has(browser, 'vv-search-detail .vv-side', { width: '340px', 'padding-top': '22px', 'padding-left': '20px' });
      await has(browser, 'vv-search-detail h2', { 'font-size': '17px', 'line-height': '24px' });
      await has(browser, 'vv-search-detail .said', { 'font-size': '16px', 'line-height': '26px', 'margin-top': '18px', 'padding-top': '18px' });
      await has(browser, 'vv-navigator .search-row', { 'padding-top': '8px', 'padding-left': '10px' });
      assert.equal((await styles(browser, 'vv-search-page [data-result][data-on]', ['background-color']))['background-color'], await token(browser, 'var(--vv-raised)'));
      assert.equal((await styles(browser, 'vv-search-page main', ['background-color']))['background-color'], await token(browser, 'var(--vv-paper)'));
      assert.equal((await styles(browser, 'vv-navigator .search-row button', ['color']))['color'], await token(browser, 'var(--vv-moss-ink)'));

      await key(browser, 'Enter', { metaKey: true });
      await eventually(() => styles(browser, 'vv-search-strip .vv-back', ['min-height', 'font-size', 'padding-left']), (found) => found?.['min-height'] === '40px' && found['font-size'] === '13px' && found['padding-left'] === '10px', { message: 'the strip' });
      const arrow = await browser.execute(() => {
        const box = (element) => element?.getBoundingClientRect();
        const icon = document.querySelector('vv-search-strip ki-icon[name="chevron-left"]');
        return { width: box(icon)?.width ?? 0, before: box(icon)?.left < box(document.querySelector('vv-search-strip .position')).left };
      });
      assert.ok(arrow.width > 0 && arrow.before, `the arrow of «Volver a la búsqueda» is drawn: ${JSON.stringify(arrow)}`);
    }, { appearance });
  });

  test(`search · hundreds folded and a window under 900 px as drawn (${appearance})`, async () => {
    await inSearch(async ({ browser }) => {
      await searchFor(browser, 'faro');
      await has(browser, 'vv-search-page [data-group]', { 'column-gap': '10px', 'font-size': '14px', 'font-weight': '600', 'border-top-width': '1px' });
      await has(browser, 'vv-search-page [data-group] ki-icon', { width: '14px', height: '14px' });
      await has(browser, 'vv-search-page [data-group] small', { 'font-size': '14px', 'font-weight': '400' });
      await browser.setWindowSize(860, 800);
      await press(browser, 'vv-search-page [data-group]');
      await until(browser, (now) => now.rows.length === 51 && now.detail === '', 'the list alone');
      await has(browser, 'vv-search-page .folded', { 'padding-top': '0px', 'padding-bottom': '10px', 'padding-left': '14px' });
      await has(browser, 'vv-search-page .folded .more', { 'margin-top': '8px', 'margin-bottom': '0px', 'margin-left': '-4px' });
      await press(browser, 'vv-search-page [data-result]');
      await until(browser, (now) => now.detail !== '', 'the detail');
      await has(browser, 'vv-search-detail', { position: 'absolute', width: '340px' });
      assert.ok(await browser.execute(() => Boolean(document.querySelector('vv-search-detail ki-icon-button[label="Cerrar el detalle"]'))));
      // The place stays chosen while the words change.
      await press(browser, 'vv-search-page .chips .vv-chip', 'Ramas');
      await write(browser, 'invierno');
      await until(browser, (now) => now.detail === '' && now.text.includes('Nada en Ramas'), 'nothing in the place chosen');
      await has(browser, 'vv-search-page .says', { 'margin-top': '24px' });
      await has(browser, 'vv-search-page .says .ways', { 'margin-top': '6px', 'margin-left': '-8px' });
      await write(browser, 'bicicleta');
      await until(browser, (now) => now.text.includes('no sale en esta obra'), 'nothing found');
      await has(browser, 'vv-search-page .says', { 'margin-top': '28px' });
    }, { appearance, files: manyParts() });
  });
}
