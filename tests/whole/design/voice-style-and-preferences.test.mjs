// gdd:prefs-4 — The pages of Preferencias and Topes use the app's tokens, in light and dark, with no counters or scores.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { launchApp } from '../support/app.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { makeSpace, removeSpace } from '../support/space.mjs';
import { eventually, page, waitForLibrary } from '../support/ui.mjs';

const look = () => {
  const root = document.querySelector('main');
  const style = getComputedStyle(root);
  return {
    background: style.backgroundColor,
    heading: getComputedStyle(document.querySelector('h1')).fontFamily,
    counters: /\d+\s*(palabras|rachas|%|puntos)/i.test(root.innerText),
    overflow: document.documentElement.scrollWidth > document.documentElement.clientWidth,
  };
};

for (const appearance of ['light', 'dark']) {
  for (const [row, ready] of [['Preferencias', 'Añadir una regla'], ['Topes y dialecto', 'Todas mis obras']]) {
    test(`prefs-4 · ${row} in ${appearance} keeps the paper, the prose heading and no counters`, async () => {
      const space = makeSpace();
      let app;
      try {
        app = await launchApp(space, { appearance });
        await sizeViewport(app.browser, 1440, 900);
        await waitForLibrary(app.browser);
        // S16 of the second design review: the two pages are reached from the foot of Tu voz.
        await page(app.browser, 'click', 'Tu voz', 'library');
        await eventually(() => page(app.browser, 'shownWords', null), (words) => words.includes('Voz actual'), { message: 'Tu voz' });
        await page(app.browser, 'click', row, null);
        await eventually(() => page(app.browser, 'shownWords', null), (words) => words.includes(ready), { message: row });
        const shown = await app.browser.execute(`return (${look.toString()})();`);
        const [first] = shown.background.match(/[\d.]+/g).map(Number);
        assert.ok(appearance === 'light' ? first > 200 : first < 90, `${appearance} paper ${shown.background}`);
        assert.match(shown.heading, /Literata|Georgia|serif/);
        assert.equal(shown.counters, false);
        assert.equal(shown.overflow, false);
      } finally {
        await app?.close();
        removeSpace(space);
      }
    });
  }
}
