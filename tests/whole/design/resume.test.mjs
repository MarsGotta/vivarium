// gdd:resume-6 — The resume matches the design canvas, with what this change makes work: opening the work shows the
// "Dónde estamos" section and the editor below it as design/canvas/Retomar.dc.html (light) and OscuroRetomar.dc.html (dark)
// draw them, and the right-hand panel as the workspace is drawn with it in Main.dc.html and OscuroMain.dc.html.
// Corrected for the owner's decision of 2026-12-11, which resume-6 now cites: the panel is shown from the first moment, though
// Retomar draws none. The regions are measured against Main, the section and the text by their place in the editor's column.
// gdd:resume-9 — Once the resume offer is gone, the workspace is laid out as in write-next-part's writing-19.
//
// resume-6: the app opens the work on the scenario's history and clock and says what it shares with Retomar.dc.html as that board
// draws it, light and dark: the section with its line, its offer and when the author last wrote, and the title and prose below. The
// right-hand panel, which Retomar does not draw, shows its tabs (the owner's decision of 2026-12-11), «Ocultar» is there
// (resume-dismiss-1), and the navigator marks the part offered.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { artboardRenderer } from '../support/artboard.mjs';
import { checkColors, checkSizesAndType, drawnMeasures, sizeViewport, webdriverScreen } from '../support/design-page.mjs';
import { boards } from '../support/same-words.mjs';
import {
  CLOSE_PART_1, TEXT, WHERE, at, branchesChangedAt, chooseWork, commitAt, launchAt, prepareSpace, readResume, shownWords, touch, waitForOffer, writeWhereWeAre,
} from '../support/resume.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openBranch, openWork, page, showsPhrase } from '../support/ui.mjs';

const PROSE = `${TEXT} Falta decidir si Iris sube al faro en el capítulo 6.`;

/** The work of resume-6: the close of part 1 finished on Thursday 3 December, and part 2 changed that night at 23:40. */
function prepareResume6() {
  const space = prepareSpace();
  writeWhereWeAre(space, PROSE);
  commitAt(space, CLOSE_PART_1, at(3, 22, 0));
  touch(space, WHERE, at(3, 22, 0));
  branchesChangedAt(space, { part1: at(2, 18, 0), part2: at(3, 23, 40) });
  return space;
}

async function withResume(appearance, run) {
  const space = prepareResume6();
  let app;
  try {
    app = await launchAt(space, at(7, 10, 0), { appearance });
    await chooseWork(app.browser);
    await waitForOffer(app.browser, PROSE, { message: `resume-6: the resume of the work in the ${appearance} appearance` });
    await run({ browser: app.browser, space, app });
  } finally {
    if (app) await app.close();
    removeSpace(space);
  }
}

/** What the drawing says nothing about, or says of a panel it does not draw. */
async function keeps({ browser }) {
  const screen = webdriverScreen(browser);
  for (const tab of ['Chat', 'Comentarios']) assert.ok((await screen.ui('find', tab, 'panel')).length > 0, `the panel shows the tab "${tab}"`);
  assert.ok(showsPhrase(await shownWords(browser), 'Ocultar'), 'resume-6: the control "Ocultar" that Retomar draws is shown (resume-dismiss-1)');
  const view = await readResume(browser, PROSE);
  assert.deepEqual(view.marked.map((row) => row.label), ['Parte (II)'], 'resume-6: the navigator does not mark part 2');
}

boards('resume-6 · the resume', withResume, [
  { board: 'Retomar', within: 'main.pane', drawnWithin: 'main', least: 4, must: ['Dónde estamos'] },
  { go: keeps },
]);

// resume-9: once the offer is gone, the workspace is laid out as writing-19 says, with part 1 open instead of part 2.
const PART_1_SIZES = {
  viewport: { width: 1440, height: 900 },
  titleBar: 52,
  row: 820,
  statusBar: 28,
  widthTolerance: 1,
  column: { width: 640, top: 36 },
  title: { text: 'Parte (I)', family: 'Literata', size: 32, lineHeight: 40, weight: 500 },
  prose: { family: 'Literata', size: 18, lineHeight: 1.7 },
  statusText: { size: 12 },
};
const LIGHT = { editor: '#FDFDFB', navigator: '#F3F2EE', panel: '#F3F2EE', prose: '#1E201C', statusText: '#646860' };

test('resume-9 · after choosing part 1 in the navigator, the workspace measures as writing-19 says in the light appearance: regions 52/820/28, widths of SinIA, a 640-point column 36 below the top, Literata 32/40/500 and 18/1.7, and the light colors', async () => {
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
