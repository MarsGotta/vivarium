// gdd:norm-9 — The check panel and the title bar's "Comprobar" match the design canvas, and the panel
// shows only what this change makes work: light (design/canvas/Comprobar.dc.html) and dark
// (design/canvas/OscuroComprobar.dc.html), at 1440×900.
//
// The artboard is rendered in WebKit at the same size and measured the same way as the app, so each
// value the app must have is read from the drawing itself (the way writing-19 does): where the heading,
// the "Sin IA" step with its "hecho", the norm line and its "Arreglar los 3", and the close button sit in
// the panel, their sizes and type, the icons, the colors, and the title bar's "Comprobar". What the
// drawing shows that this change does not make work (the spelling line, the names that look like roots,
// "Oficio de esta parte", the "Consistencia" and "Corrección" steps and the panel's end) must not be on
// screen: that list is read from the drawing too, as every word it holds besides the five that work.
//
// A machine does not judge the whole picture yet (the brief's Gates: the reviewer and the person compare
// screenshots, as for writing-15). The capture test below writes them: for each appearance, the app with
// the check panel open, the artboard, and both side by side, in GDD_EVIDENCE_DIR or a new temporary folder.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { COPY, makeNormSpace, norm, normOnDrawing, openPart2, panelDifferences, pressComprobar, waitForLine } from '../support/norm.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';

const DESIGN_COPY = { heading: COPY.heading, step: COPY.step, done: COPY.done, line: COPY.three, fix: COPY.fix3 };

/** Part 2 of the norm-check fixture open in the app at 1440×900 in `appearance`, after pressing "Comprobar". */
async function openChecked(appearance) {
  const space = makeNormSpace();
  let app;
  try {
    app = await launchApp(space, { appearance: appearance.toLowerCase() });
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await openPart2(browser);
    await eventually(() => browser.execute('return document.fonts.status'), (s) => s === 'loaded', { timeout: 10_000, message: 'the fonts finishing loading' });
    await pressComprobar(browser);
    await waitForLine(browser, COPY.three);
    await sleep(500);
  } catch (error) {
    if (app) await app.close();
    removeSpace(space);
    throw error;
  }
  return {
    browser: app.browser,
    async close() {
      await app.close();
      removeSpace(space);
    },
  };
}

async function drawing(renderer, artboard) {
  const { page } = await renderer.render(artboard);
  await sleep(300);
  return normOnDrawing(page, 'design', DESIGN_COPY);
}

for (const [appearance, artboard] of [['Light', 'Comprobar'], ['Dark', 'OscuroComprobar']]) {
  test(`norm-9 · in the ${appearance.toLowerCase()} appearance at 1440×900 the check panel and the title bar's "Comprobar" measure as ${artboard}.dc.html draws them and show only the "Sin IA" step with its norm line`, async () => {
    const renderer = await artboardRenderer();
    let drawn;
    try {
      drawn = await drawing(renderer, artboard);
    } finally {
      await renderer.close();
    }
    assert.ok(drawn.panel && drawn.pieces.heading && drawn.pieces.fix, `the artboard ${artboard} does not draw the check panel the way this check reads it`);

    const opened = await openChecked(appearance);
    try {
      const app = await norm(opened.browser, 'design', DESIGN_COPY);
      panelDifferences(app, drawn, appearance === 'Dark', `the check panel in the ${appearance.toLowerCase()} appearance does not match ${artboard}.dc.html`).assertNone();
    } finally {
      await opened.close();
    }
  });
}

const OUT = process.env.GDD_EVIDENCE_DIR ? path.resolve(process.env.GDD_EVIDENCE_DIR) : mkdtempSync(path.join(tmpdir(), 'vivarium-norm-9-'));

for (const [appearance, artboard] of [['Light', 'Comprobar'], ['Dark', 'OscuroComprobar']]) {
  test(`norm-9 · capture the check panel in the ${appearance.toLowerCase()} appearance beside ${artboard} for the reviewer and the person`, async (t) => {
    mkdirSync(OUT, { recursive: true });
    const name = appearance.toLowerCase();
    const renderer = await artboardRenderer();
    try {
      const { page: drawingPage } = await renderer.render(artboard);
      const drawn = await drawingPage.screenshot({ type: 'png' });
      writeFileSync(path.join(OUT, `norm-9-${name}-artboard.png`), drawn);

      const opened = await openChecked(appearance);
      let shot;
      try {
        shot = Buffer.from(await opened.browser.takeScreenshot(), 'base64');
      } finally {
        await opened.close();
      }
      assert.ok(shot.length > 0, 'the app gave no screenshot');
      writeFileSync(path.join(OUT, `norm-9-${name}-app.png`), shot);

      const { page: pair } = await renderer.render('Comprobar', { width: 2900, height: 940 });
      await pair.setContent(
        `<body style="margin:0;display:flex;gap:20px;background:#888;align-items:flex-start">` +
          `<figure style="margin:0"><figcaption style="font:13px sans-serif;height:20px">Vivarium (${name})</figcaption><img style="width:1440px" src="data:image/png;base64,${shot.toString('base64')}"></figure>` +
          `<figure style="margin:0"><figcaption style="font:13px sans-serif;height:20px">${artboard}.dc.html</figcaption><img style="width:1440px" src="data:image/png;base64,${drawn.toString('base64')}"></figure>` +
          `</body>`,
      );
      writeFileSync(path.join(OUT, `norm-9-${name}-side-by-side.png`), await pair.screenshot({ type: 'png', fullPage: true }));
      t.diagnostic(`screenshots for the reviewer and the person: ${OUT}`);
    } finally {
      await renderer.close();
    }
  });
}
