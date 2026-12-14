// gdd:versions-3 and gdd:versions-4 — The Versions panel and the read-only view of a version match the design
// canvas, with what this change makes work: the panel lists "Ahora" and the versions of the open branch, and
// choosing one shows its text read-only, as design/canvas/Versiones.dc.html (light) and OscuroVersiones.dc.html
// (dark) draw them.
//
// Each test renders the artboard in WebKit at 1440×900 and checks that the drawing says what the scenarios say
// (so that a contradiction between a scenario and the drawing is reported as such), then opens the work in the
// app on the history and clock the scenarios name, with a 1440×900 web view in the appearance asked through
// VIVARIUM_DEBUG_APPEARANCE, and compares the panel, its list and its rows, the bar of the version, its
// buttons, its title, its prose and its note with the drawing's: place, sizes, type, colors and copy. The
// three working tabs follow the canvas order (writing-18, comments-8 and versions-3). The panel opens on
// the chat (writing-18), so the author chooses the tab of the versions first.
// The reviewer and the person compare the screenshots the test writes (the app, the artboard, and both side by
// side) in GDD_EVIDENCE_DIR, or in a new temporary folder named in the output.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { artboardRenderer } from '../support/artboard.mjs';
import { sizeViewport } from '../support/design-page.mjs';
import { reviewComment, seedComments } from '../support/review-comments.mjs';
import { bytes, removeSpace, splitBranch } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork, page } from '../support/ui.mjs';
import {
  AUTOMATIC, DRAWN_NAMES, DRAWN_PROSE, PART_2, chooseRow, chooseVersionsTab, launchVersions, moment, panelRows, prepareDrawnSpace,
  versionsPage,
} from '../support/versions.mjs';
import { compareVersions, measureInApp, measureOnArtboard } from '../support/versions-design.mjs';

/** Wednesday 9 December 2026 at 15:10: the moment the drawing's "Hoy, 15:10" is. */
const NOW = moment(2026, 12, 9, 15, 10);
const HINT = 'Automáticas al hacer una pausa larga, al aceptar una propuesta y al cerrar un ciclo.';
const NOTE = 'Recuperar no borra nada: crea una versión nueva con este texto.';
const OUT = process.env.GDD_EVIDENCE_DIR ? path.resolve(process.env.GDD_EVIDENCE_DIR) : mkdtempSync(path.join(tmpdir(), 'vivarium-versions-'));

function visibleHighlights() {
  return [...document.querySelectorAll('main .vv-leaf')]
    .filter((mark) => mark.getClientRects().length > 0)
    .map((mark) => mark.textContent);
}

for (const [appearance, artboard] of [['light', 'Versiones'], ['dark', 'OscuroVersiones']]) {
  test(`versions-3 · in the ${appearance} appearance at 1440×900, the Versions panel and the read-only view of a version match ${artboard}.dc.html in layout, spacing, sizes, type, colors, icons and copy, and give the panel to the versions, with no tabs over them`, async (t) => {
    mkdirSync(OUT, { recursive: true });
    const renderer = await artboardRenderer();
    const space = prepareDrawnSpace(NOW);
    let app;
    try {
      const { page: drawing } = await renderer.render(artboard);
      const drawn = await measureOnArtboard(drawing);
      // The drawing says what the scenarios say.
      // The versions take the panel for a while (the December proposal): the drawing has no tabs over them, and a way back to the chat.
      assert.deepEqual(drawn.tabs.map((tab) => tab.text), [], `the artboard ${artboard} draws tabs over the versions`);
      assert.equal(drawn.title?.text, 'Versiones de esta rama', `the artboard ${artboard} does not show "Versiones de esta rama"`);
      assert.equal(drawn.hint?.text, HINT, `the artboard ${artboard} disagrees with versions-3 on the line under the title`);
      assert.deepEqual(drawn.rows.map((row) => row.primary), ['Ahora', ...DRAWN_NAMES], `the artboard ${artboard} disagrees with versions-3 on the versions of the branch`);
      assert.deepEqual(
        drawn.rows.map((row) => row.secondary),
        ['Hoy, 15:10', 'Hoy, 15:02', 'Hoy, 14:20', '4 dic · con nombre', '14 nov · con nombre'],
        `the artboard ${artboard} disagrees with versions-3 on the day, time and kind of each version`,
      );
      assert.equal(drawn.rows.find((row) => row.primary === AUTOMATIC)?.selected, true, `the artboard ${artboard} does not mark the version being read`);
      assert.equal(drawn.name?.text, 'Automática · hoy, 14:20', `the artboard ${artboard} disagrees with versions-4 on the name of the version`);
      assert.equal(drawn.solo?.text, '· solo lectura', `the artboard ${artboard} does not show "· solo lectura"`);
      assert.deepEqual(drawn.buttons.map((button) => button.text), ['Volver a ahora', 'Recuperar esta versión'], `the artboard ${artboard} disagrees with versions-4 on the buttons`);
      assert.equal(drawn.note?.text, NOTE, `the artboard ${artboard} disagrees with versions-4 on the note`);
      assert.deepEqual(drawn.paragraphs, DRAWN_PROSE, `the artboard ${artboard} shows another text than the version's`);
      const shotDrawn = await drawing.screenshot({ type: 'png' });
      writeFileSync(path.join(OUT, `versions-${appearance}-artboard.png`), shotDrawn);

      // Comments-8 highlights the live text. Versions-4 shows a separate read-only view.
      const quote = 'El muelle olía a sal y a gasóleo';
      seedComments(space, [reviewComment(splitBranch(bytes(space, PART_2)).body, quote)]);
      app = await launchVersions(space, { now: NOW, appearance });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openWork(browser);
      await expandAll(browser);
      await openBranch(browser, 'Parte (II)');
      await eventually(() => browser.execute(visibleHighlights), (marks) => marks.includes(quote),
        { message: 'the comment highlight on the live text' });
      await chooseVersionsTab(browser);
      await eventually(() => panelRows(browser), (rows) => rows.length === 5, { timeout: 10_000, message: 'the panel listing "Ahora" and the four versions of part 2' });
      await chooseRow(browser, AUTOMATIC);
      await eventually(() => versionsPage(browser, 'reading'), (shown) => shown !== null, { timeout: 8000, message: 'the read-only view of the version' });
      await eventually(() => browser.execute('return document.fonts.status'), (status) => status === 'loaded', { timeout: 10_000, message: 'the fonts finishing loading' });
      await sleep(400);

      const shotApp = Buffer.from(await browser.takeScreenshot(), 'base64');
      assert.ok(shotApp.length > 0, 'the app gave no screenshot');
      writeFileSync(path.join(OUT, `versions-${appearance}-app.png`), shotApp);
      const { page: pair } = await renderer.render('Versiones', { width: 2900, height: 940 });
      await pair.setContent(
        `<body style="margin:0;display:flex;gap:20px;background:#888;align-items:flex-start">` +
          `<figure style="margin:0"><figcaption style="font:13px sans-serif;height:20px">Vivarium (${appearance})</figcaption><img style="width:1440px" src="data:image/png;base64,${shotApp.toString('base64')}"></figure>` +
          `<figure style="margin:0"><figcaption style="font:13px sans-serif;height:20px">${artboard}.dc.html</figcaption><img style="width:1440px" src="data:image/png;base64,${shotDrawn.toString('base64')}"></figure>` +
          `</body>`,
      );
      writeFileSync(path.join(OUT, `versions-${appearance}-side-by-side.png`), await pair.screenshot({ type: 'png', fullPage: true }));
      t.diagnostic(`screenshots for the reviewer and the person: ${OUT}`);

      assert.deepEqual(await browser.execute(visibleHighlights), [], 'the version preview shows live comment highlights');
      const measured = await measureInApp(browser);
      compareVersions(measured, drawn, { what: `the versions screen in the ${appearance} appearance does not match ${artboard}.dc.html` });

      const screen = await page(browser, 'shownWords', null);
      for (const word of ['commit', 'hash']) assert.ok(!screen.some((shown) => new RegExp(word, 'i').test(shown)), `the screen shows the word "${word}"`);
      assert.ok(!screen.some((shown) => /^[0-9a-f]{7,64}$/.test(shown)), 'the screen shows a hash of a version');
      await page(browser, 'click', 'Volver a ahora', 'editor');
      await eventually(() => browser.execute(visibleHighlights), (marks) => marks.includes(quote),
        { message: 'the comment highlight after returning to the live text' });
    } finally {
      if (app) await app.close();
      await renderer.close();
      removeSpace(space);
    }
  });
}
