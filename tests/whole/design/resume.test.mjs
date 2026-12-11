// gdd:resume-6 — The resume matches the design canvas, with what this change makes work: opening the work shows the
// "Dónde estamos" section and the editor below it as design/canvas/Retomar.dc.html (light) and OscuroRetomar.dc.html (dark)
// draw them, and the right-hand panel as the workspace is drawn with it in Main.dc.html and OscuroMain.dc.html.
// Corrected for the owner's decision of 2026-12-11, which resume-6 now cites: the panel is shown from the first moment, though
// Retomar draws none. The regions are measured against Main, the section and the text by their place in the editor's column.
// gdd:resume-9 — Once the resume offer is gone, the workspace is laid out as in write-next-part's writing-19.
//
// resume-6: each test renders the artboard in WebKit at 1440×900 and checks that the drawing says what the scenario says
// (so that a contradiction between the scenario and the drawing is reported as such), then opens the work in the app on
// the scenario's history and clock, with a 1440×900 web view in the appearance asked through VIVARIUM_DEBUG_APPEARANCE,
// and compares the section, its icon, text, button and meta lines, and the title and prose below it, with the drawing's:
// place, sizes, type, colors and copy. What the drawing shows and the change leaves for later (the underlines
// of "Iris" and "la campana") must be absent. The reviewer and the person compare the screenshots the test writes
// (the app, the artboard, and both side by side) in GDD_EVIDENCE_DIR, or in a new temporary folder named in the output.
// Corrected for the owner's decision of 2026-12-11 (every feature the canvas draws belongs to the first version): "Ocultar" is
// built (resume-dismiss-1), so the section now shows it, as Retomar draws it, and only the underlines are left for later.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, checkColors, checkRegionsAsDrawn, checkSizesAndType, drawnMeasures, sizeViewport, webdriverScreen } from '../support/design-page.mjs';
import { measureInApp, measureOnArtboard, compareResume } from '../support/resume-design.mjs';
import {
  CLOSE_PART_1, TEXT, WHERE, at, branchesChangedAt, chooseWork, commitAt, launchAt, prepareSpace, readResume, shownWords, touch, waitForOffer, writeWhereWeAre,
} from '../support/resume.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openBranch, openWork, page, showsPhrase } from '../support/ui.mjs';

const PROSE = `${TEXT} Falta decidir si Iris sube al faro en el capítulo 6.`;
const OUT = process.env.GDD_EVIDENCE_DIR ? path.resolve(process.env.GDD_EVIDENCE_DIR) : mkdtempSync(path.join(tmpdir(), 'vivarium-resume-6-'));

/** The work of resume-6: the close of part 1 finished on Thursday 3 December, and part 2 changed that night at 23:40. */
function prepareResume6() {
  const space = prepareSpace();
  writeWhereWeAre(space, PROSE);
  commitAt(space, CLOSE_PART_1, at(3, 22, 0));
  touch(space, WHERE, at(3, 22, 0));
  branchesChangedAt(space, { part1: at(2, 18, 0), part2: at(3, 23, 40) });
  return space;
}

for (const [appearance, artboard, workspace] of [['light', 'Retomar', 'Main'], ['dark', 'OscuroRetomar', 'OscuroMain']]) {
  test(`resume-6 · in the ${appearance} appearance at 1440×900, the resume matches ${artboard}.dc.html in layout, spacing, sizes, type, colors, icons and copy, beside the panel of ${workspace}.dc.html, and lacks only the underlines`, async (t) => {
    mkdirSync(OUT, { recursive: true });
    const renderer = await artboardRenderer();
    const space = prepareResume6();
    let app;
    try {
      const { page: drawing } = await renderer.render(artboard);
      const drawn = await measureOnArtboard(drawing, PROSE);
      assert.equal(drawn.heading?.text, 'Dónde estamos', `the artboard ${artboard} does not show "Dónde estamos"`);
      assert.equal(drawn.day?.text, '· escrito al cerrar el ciclo, hace 4 días', `the artboard ${artboard} disagrees with resume-6 on when it was written`);
      assert.equal(drawn.button?.text, 'Seguir en la parte (II)', `the artboard ${artboard} disagrees with resume-6 on the offer`);
      assert.equal(drawn.last?.text, 'Lo último que escribiste, el jueves a las 23:40', `the artboard ${artboard} disagrees with resume-6 on when the author last wrote`);
      assert.equal(drawn.paragraph?.text, PROSE, `the artboard ${artboard} disagrees with resume-6 on the text of "Dónde estamos"`);
      const shotDrawn = await drawing.screenshot({ type: 'png' });
      writeFileSync(path.join(OUT, `resume-6-${appearance}-artboard.png`), shotDrawn);

      app = await launchAt(space, at(7, 10, 0), { appearance });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await chooseWork(browser);
      await waitForOffer(browser, PROSE, { message: `resume-6: the resume of the work in the ${appearance} appearance` });
      await eventually(() => browser.execute('return document.fonts.status'), (s) => s === 'loaded', { timeout: 10_000, message: 'the fonts finishing loading' });
      await sleep(400);

      const shotApp = Buffer.from(await browser.takeScreenshot(), 'base64');
      assert.ok(shotApp.length > 0, 'the app gave no screenshot');
      writeFileSync(path.join(OUT, `resume-6-${appearance}-app.png`), shotApp);
      const { page: pair } = await renderer.render('Retomar', { width: 2900, height: 940 });
      await pair.setContent(
        `<body style="margin:0;display:flex;gap:20px;background:#888;align-items:flex-start">` +
          `<figure style="margin:0"><figcaption style="font:13px sans-serif;height:20px">Vivarium (${appearance})</figcaption><img style="width:1440px" src="data:image/png;base64,${shotApp.toString('base64')}"></figure>` +
          `<figure style="margin:0"><figcaption style="font:13px sans-serif;height:20px">${artboard}.dc.html</figcaption><img style="width:1440px" src="data:image/png;base64,${shotDrawn.toString('base64')}"></figure>` +
          `</body>`,
      );
      writeFileSync(path.join(OUT, `resume-6-${appearance}-side-by-side.png`), await pair.screenshot({ type: 'png', fullPage: true }));
      t.diagnostic(`screenshots for the reviewer and the person: ${OUT}`);

      const withPanel = (await drawnMeasures(renderer, workspace)).measure;
      const measured = await measureInApp(browser, PROSE);
      compareResume(measured, drawn, { what: `the resume in the ${appearance} appearance does not match ${artboard}.dc.html`, layout: withPanel.regions.editor });

      // The right-hand panel is shown as the workspace shows it with any open branch: its tabs, and the regions' sizes and colors of Main.
      const panel = new Differences(`the resume in the ${appearance} appearance does not show the panel as ${workspace}.dc.html does`);
      const screen = webdriverScreen(browser);
      const measure = await screen.design('measure');
      checkRegionsAsDrawn(measure, withPanel, panel);
      for (const name of ['editor', 'navigator', 'panel']) panel.equal(`the ${name}'s background`, measure.backgrounds[name], withPanel.backgrounds[name]);
      for (const tab of ['Chat', 'Comentarios', 'Versiones']) panel.ok(`the panel shows the tab "${tab}"`, (await screen.ui('find', tab, 'panel')).length > 0);
      panel.assertNone();

      // What the drawing shows and this change leaves for later is absent.
      const words = await shownWords(browser);
      assert.ok(showsPhrase(words, 'Ocultar'), 'resume-6: the control "Ocultar" that Retomar draws is shown (resume-dismiss-1)');
      const underlines = await page(browser, 'underlinesInProse');
      assert.ok(Array.isArray(underlines) && underlines.length === 0, `resume-6: the prose shows underlines, which come with goal #5: ${(underlines ?? []).join(', ')}`);
      const view = await readResume(browser, PROSE);
      assert.deepEqual(view.marked.map((row) => row.label), ['Parte (II)'], 'resume-6: the navigator does not mark part 2');
    } finally {
      if (app) await app.close();
      await renderer.close();
      removeSpace(space);
    }
  });
}

// resume-9: once the offer is gone, the workspace is laid out as writing-19 says, with part 1 open instead of part 2.
const PART_1_SIZES = {
  viewport: { width: 1440, height: 900 },
  titleBar: 52,
  row: 816,
  statusBar: 32,
  widthTolerance: 1,
  column: { width: 640, top: 56 },
  title: { text: 'Parte (I)', family: 'Literata', size: 30, lineHeight: 40, weight: 500 },
  prose: { family: 'Literata', size: 18, lineHeight: 1.7 },
  statusText: { size: 12 },
};
const LIGHT = { editor: '#FDFDFB', navigator: '#F3F2EE', panel: '#F3F2EE', prose: '#1E201C', statusText: '#555950' };

test('resume-9 · after choosing part 1 in the navigator, the workspace measures as writing-19 says in the light appearance: regions 52/816/32, widths of SinIA, a 640-point column 56 below the top, Literata 30/40/500 and 18/1.7, and the light colors', async () => {
  const renderer = await artboardRenderer();
  const space = prepareResume6();
  let app;
  try {
    const drawn = (await drawnMeasures(renderer, 'SinIA')).measure;
    app = await launchAt(space, at(7, 10, 0), { appearance: 'light' });
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await openWork(browser);
    await waitForOffer(browser, PROSE, { message: 'resume-9: the screen offering "Seguir en la parte (II)" above part 2' });
    await openBranch(browser, 'Parte (I)');
    await eventually(
      // Corrected for docs-1: the navigator now lists "Dónde estamos" among the work's documents, so the offer is looked for in the editor.
      async () => (await page(browser, 'shownWords', 'editor')) ?? [],
      (words) => !showsPhrase(words, 'Dónde estamos') && !words.some((w) => /^Seguir en\b/.test(w)),
      { timeout: 6000, message: 'resume-9: the screen no longer showing "Dónde estamos" or "Seguir en…" once part 1 is chosen' },
    );
    await eventually(() => browser.execute('return document.fonts.status'), (s) => s === 'loaded', { timeout: 10_000, message: 'the fonts finishing loading' });
    await sleep(300);
    const measure = await webdriverScreen(browser).design('measure');
    checkSizesAndType(measure, PART_1_SIZES, drawn, { what: 'part 1 chosen after the resume does not measure as writing-19 says' });
    checkColors(measure, LIGHT, { what: 'part 1 chosen after the resume does not have the light colors of writing-19' });
  } finally {
    if (app) await app.close();
    await renderer.close();
    removeSpace(space);
  }
});
