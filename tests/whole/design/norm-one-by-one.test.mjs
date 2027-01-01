// gdd:norm-14 — «Uno a uno» in «Revisar» looks as the cell «E54 · Al momento, uno a uno» of EstadosRevision.dc.html draws it,
// light and dark. ComprobarUnoAUno went with «Comprobar» on 24 December 2026.
import assert from 'node:assert/strict';
import { launchApp } from '../support/app.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { makeNormSpace, openPart2, pressInPanel, pressReview, waitForResult } from '../support/norm.mjs';
import { boards, piece } from '../support/same-words.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const step = (browser) => browser.execute(() => document.querySelector('vv-review-steps')?.textContent.replace(/\s+/g, ' ') ?? '');

const stepping = async (appearance, work) => {
  const space = makeNormSpace();
  let app;
  try {
    app = await launchApp(space, { appearance });
    await work({ app, browser: app.browser });
  } finally {
    await app?.close();
    removeSpace(space);
  }
};

/** Goes one by one until the slip on screen is one of «Rayas y comillas», as the cell draws it. */
async function toAMark({ browser }) {
  await sizeViewport(browser, 1440, 900);
  await openPart2(browser);
  await pressReview(browser);
  await waitForResult(browser);
  await pressInPanel(browser, 'Uno a uno');
  await eventually(async () => {
    const now = await step(browser);
    if (/Rayas y comillas ·/.test(now)) return true;
    await pressInPanel(browser, 'Dejar así');
    return false;
  }, Boolean, { message: 'a slip of «Rayas y comillas»' });
  await eventually(() => browser.execute(() => document.querySelectorAll('main .vv-norm-current').length), (count) => count === 1,
    { message: 'one slip is drawn apart in the text' });
  assert.match(await step(browser), /Arreglar.*Dejar así/);
}

boards('norm-14 · one by one', stepping, [
  { go: toAMark, board: 'EstadosRevision', cell: 'E54 · Al momento, uno a uno', within: 'vv-review-steps', least: 2 },
  // Revisar marks the slip with the stronger leaf alone, so its line is where it was: the outline the app adds takes no room.
  { board: 'Revisar', within: 'main .vv-norm-current', drawnWithin: 'main .vv-leaf-on', least: 0, ignoring: ['surface'],
    pieces: [piece('the slip it is on', 'main .vv-norm-current', 'main .vv-leaf-on', ['padding-top', 'padding-right', 'padding-bottom', 'padding-left'])] },
]);
