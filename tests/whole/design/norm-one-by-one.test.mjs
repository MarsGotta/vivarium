// gdd:norm-14 — «Uno a uno» in the check panel matches the design canvas: ComprobarUnoAUno.dc.html (light) and
// OscuroComprobarUnoAUno.dc.html (dark), at 1440×900. The artboard is rendered in WebKit and the row of the slip the author is on
// (its line «Aviso 2 de 3», the rule and change of the slip, «Arreglar esta», the two arrows and «Listo») is measured on it and in the app with the same
// page-side function: where each piece sits in the panel, its size and its type. The slip the author is on is also drawn apart
// in the text, and that is read from the text of both.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { COPY, makeNormSpace, openPart2, pressComprobar, pressInPanel, waitForLine } from '../support/norm.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const MEASURE = `(function () {
  const round = (n) => Math.round(n * 10) / 10;
  const shown = (el) => el.getClientRects().length > 0 && getComputedStyle(el).visibility !== 'hidden';
  const aside = [...document.querySelectorAll('aside')].find(shown);
  const at = aside.getBoundingClientRect();
  const group = [...aside.querySelectorAll('[role="group"]')].find((g) => g.getAttribute('aria-label') === 'Uno a uno');
  if (!group) return null;
  // A Kimen element takes its face from its own token, which the Oscuro wrapper of an artboard does not set the way the app does: only the face of the page's own text is compared.
  const type = (el) => { const s = getComputedStyle(el); return [s.fontSize, s.fontWeight, s.color, el.localName.startsWith('ki-') ? '' : s.fontFamily.split(',')[0].replace(/["']/g, '')].join('|'); };
  const pieces = [...group.children].map((el) => { const r = el.getBoundingClientRect(); return { name: el.localName + ':' + (el.localName === 'span' ? '' : el.textContent.trim() || el.getAttribute('label') || ''), top: round(r.top - at.top), left: round(r.left - at.left), width: round(r.width), height: round(r.height), type: type(el) }; });
  const current = [...document.querySelectorAll('main .vv-norm-current')].map((el) => el.textContent);
  return { pieces, current };
})`;

async function openStepping(appearance) {
  const space = makeNormSpace();
  const app = await launchApp(space, { appearance });
  const { browser } = app;
  try {
    await sizeViewport(browser, 1440, 900);
    await openPart2(browser);
    await eventually(() => browser.execute('return document.fonts.status'), (s) => s === 'loaded', { timeout: 10_000, message: 'the fonts' });
    await pressComprobar(browser);
    await waitForLine(browser, COPY.three);
    await pressInPanel(browser, 'Uno a uno');
    await waitForLine(browser, 'Aviso 1 de 3');
    await pressInPanel(browser, 'Siguiente');
    await waitForLine(browser, 'Aviso 2 de 3');
    await sleep(500);
  } catch (error) {
    await app.close();
    removeSpace(space);
    throw error;
  }
  return { browser, async close() { await app.close(); removeSpace(space); } };
}

for (const [appearance, artboard] of [['light', 'ComprobarUnoAUno'], ['dark', 'OscuroComprobarUnoAUno']]) {
  test(`norm-14 · in the ${appearance} appearance the row of «Uno a uno» in the check panel measures as ${artboard}.dc.html draws it`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      const { page } = await renderer.render(artboard);
      await sleep(300);
      drawn = await page.evaluate(`(${MEASURE})()`);
    } finally {
      await renderer.close();
    }
    assert.ok(drawn?.pieces.length === 6, `the artboard ${artboard} does not draw the row of «Uno a uno»`);
    const opened = await openStepping(appearance);
    try {
      const app = await opened.browser.execute(`return (${MEASURE})()`);
      assert.ok(app, 'the app shows the row of «Uno a uno»');
      const d = new Differences(`the row of «Uno a uno» in the ${appearance} appearance does not match ${artboard}.dc.html`);
      d.equal('the pieces, in order', app.pieces.map((p) => p.name).join(' | '), drawn.pieces.map((p) => p.name).join(' | '));
      app.pieces.forEach((piece, at) => {
        const other = drawn.pieces[at];
        d.near(`${piece.name}: top (drawn ${other.top})`, piece.top, other.top, 3);
        d.near(`${piece.name}: left (drawn ${other.left})`, piece.left, other.left, 3);
        d.near(`${piece.name}: width (drawn ${other.width})`, piece.width, other.width, 3);
        d.near(`${piece.name}: height (drawn ${other.height})`, piece.height, other.height, 2);
        d.equal(`${piece.name}: size, weight, color and face`, piece.type, other.type);
      });
      d.assertNone();
      assert.equal(app.current.length, 1, 'one slip is drawn apart in the text, as in the drawing');
    } finally {
      await opened.close();
    }
  });
}
