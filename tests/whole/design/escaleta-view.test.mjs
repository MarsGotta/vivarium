// gdd:docs-14 — The Escaleta's view matches the design canvas: no artboard drew it, so "Escaleta.dc.html" (light) and
// "OscuroEscaleta.dc.html" (dark) draw it with the canvas's own paper, cards, rows, type and moss.
//
// Each test renders the artboard in WebKit at 1440×900, opens the fixture's Escaleta in the app in the appearance asked through
// VIVARIUM_DEBUG_APPEARANCE with a 1440×900 web view, and compares each part (from the corner of the view) with the drawing's:
// its box, its type, its colors. The width of a word is not compared, because the drawing is rendered without the fonts the app
// ships; the grid's columns, the heights and the paddings are.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';
import { inOutline, openEscaleta, outlineSpace, waitForOutline } from '../support/outline.mjs';
import { measureInApp, measureOnArtboard } from '../support/outline-design.mjs';
import { segmentWords } from '../support/segments.mjs';

const OUT = process.env.GDD_EVIDENCE_DIR ? path.resolve(process.env.GDD_EVIDENCE_DIR) : mkdtempSync(path.join(tmpdir(), 'vivarium-docs-14-'));
const TYPE = ['family', 'size', 'weight', 'lineHeight', 'color', 'letterSpacing'];
const BOX = ['top', 'height'];
const NEAR = 1;

/** One part: both are there, and the keys named are the same. */
function part(d, name, app, drawn, { keys = [], box = BOX, left = false, width = false, near = NEAR } = {}) {
  if (!app || !drawn) return d.ok(`${name} is shown in the app and in the drawing`, false, `app ${Boolean(app)}, drawing ${Boolean(drawn)}`);
  for (const key of box) d.near(`${name}: ${key}`, app[key], drawn[key], near);
  if (left) d.near(`${name}: left`, app.left, drawn.left, near);
  if (width) d.near(`${name}: width`, app.width, drawn.width, near);
  for (const key of keys) d.equal(`${name}: ${key}`, app[key], drawn[key]);
}

function compareView(app, drawn, what) {
  const d = new Differences(what);
  part(d, 'the heading', app.heading, drawn.heading, { keys: TYPE, left: true });
  part(d, 'the line under it', app.intro, drawn.intro, { keys: TYPE, left: true });
  part(d, 'the outline above its heading', app.outline, drawn.outline, { keys: ['border'], box: ['height'], width: true });
  for (const [name, a, b] of [['the folded section', app.folded, drawn.folded], ['the open section', app.card, drawn.card]]) {
    part(d, name, a, b, { keys: ['background', 'border', 'radius'], left: true, width: true });
  }
  part(d, "the folded section's chevron", app.foldedToggle, drawn.foldedToggle, { keys: ['color'], left: true, width: true });
  part(d, "the folded section's title", app.foldedTitle, drawn.foldedTitle, { keys: TYPE, box: ['top', 'height'], left: true });
  part(d, "the folded section's status", app.foldedState, drawn.foldedState, { keys: TYPE, box: ['top', 'height', 'right'] });
  part(d, "the open section's head", app.head, drawn.head, { keys: ['background'], left: true, width: true });
  part(d, "the open section's chevron", app.toggle, drawn.toggle, { keys: ['color'], left: true, width: true });
  part(d, "the open section's title", app.title, drawn.title, { keys: TYPE, left: true });
  part(d, "the open section's type", app.kind, drawn.kind, { keys: TYPE, box: ['top', 'height'] });
  part(d, 'the plan', app.plan, drawn.plan, { keys: TYPE, left: true, width: true });
  part(d, 'the rows', app.rows, drawn.rows, { keys: ['border'], left: true, width: true });
  for (const index of [0, 1, 2]) {
    const row = `row${index}`;
    part(d, `row ${index + 1}`, app[row], drawn[row], { keys: ['radius'], left: true, width: true });
    part(d, `row ${index + 1}: its title`, app[`${row}Label`], drawn[`${row}Label`], { keys: TYPE, box: ['left', 'top', 'height'] });
    part(d, `row ${index + 1}: its type`, app[`${row}Kind`], drawn[`${row}Kind`], { keys: TYPE, box: ['left', 'top', 'height'] });
    part(d, `row ${index + 1}: its status`, app[`${row}State`], drawn[`${row}State`], { keys: TYPE, box: ['left', 'top', 'height'] });
    part(d, `row ${index + 1}: its words`, app[`${row}Words`], drawn[`${row}Words`], { keys: TYPE, box: ['right', 'top', 'height'] });
    if (app[`${row}Pov`] && drawn[`${row}Pov`]) part(d, `row ${index + 1}: who tells it`, app[`${row}Pov`], drawn[`${row}Pov`], { keys: TYPE, box: ['left', 'top', 'height'] });
  }
  part(d, '«Sigues en»', app.badge, drawn.badge, { box: ['top', 'height'] });
  d.equal('«Sigues en»: its colors', JSON.stringify(app.badgeInner), JSON.stringify(drawn.badgeInner));
  part(d, 'a link of the text', app.link, drawn.link, { keys: ['color', 'decoration'], box: [] });
  d.assertNone();
}

for (const [appearance, artboard] of [['light', 'Escaleta'], ['dark', 'OscuroEscaleta']]) {
  test(`docs-14 · in the ${appearance} appearance at 1440×900, the Escaleta's view matches ${artboard}.dc.html in place, sizes, type and colors`, async (t) => {
    mkdirSync(OUT, { recursive: true });
    const renderer = await artboardRenderer();
    const space = outlineSpace();
    try {
      const { page: drawing } = await renderer.render(artboard);
      const drawn = await measureOnArtboard(drawing);
      assert.ok(drawn.heading && drawn.card && drawn.row2, `the artboard ${artboard} does not draw the view`);
      writeFileSync(path.join(OUT, `docs-14-${appearance}-artboard.png`), await drawing.screenshot({ type: 'png' }));
      await inOutline(space, async ({ browser }) => {
        await sizeViewport(browser, 1440, 900);
        await openEscaleta(browser);
        await waitForOutline(browser);
        const scheme = await browser.execute('return matchMedia("(prefers-color-scheme: dark)").matches');
        assert.equal(scheme, appearance === 'dark', 'the web view is in the asked appearance');
        await eventually(() => browser.execute('return document.fonts.status'), (s) => s === 'loaded', { timeout: 10_000, message: 'the fonts finishing loading' });
        await eventually(() => browser.execute('return document.querySelectorAll("main .vv-prose a.vv-outline-link").length'), (count) => count > 0, { message: 'the links of the text' });
        await sleep(400);
        writeFileSync(path.join(OUT, `docs-14-${appearance}-app.png`), Buffer.from(await browser.takeScreenshot(), 'base64'));
        t.diagnostic(`screenshots for the reviewer and the person: ${OUT}`);
        compareView(await measureInApp(browser), drawn, `the Escaleta's view in the ${appearance} appearance does not match ${artboard}.dc.html`);
        // «Recorrido | Tablero | Texto» as the boards draw them: the longest word has the room it takes, the other two share the rest.
        assert.deepEqual(await browser.execute(segmentWords, 'vv-view-toggle'), { widths: [92, 84, 84], cut: [], out: [] });
      }, { appearance });
    } finally {
      await renderer.close();
      removeSpace(space);
    }
  });
}
