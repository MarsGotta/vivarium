// gdd:outline-view-design-1 — The Escaleta's Recorrido matches the design canvas, light and dark: "DocEscaleta.dc.html" and
// "OscuroDocEscaleta.dc.html" draw the head with its numbers, the card with its legend, the stations, the rows aligned under
// them and the open station's parts.
// gdd:outline-view-design-2 — The Escaleta's Tablero matches "DocEscaletaTablero.dc.html": its top bar, its columns, their
// captions, their cards and «Añadir parte».
//
// Each test renders the artboard in WebKit at 1440×900, opens the fixture's Escaleta in the app (fixture "outline-views",
// invented text) in the appearance asked through VIVARIUM_DEBUG_APPEARANCE with a 1440×900 web view, and compares each part,
// from the head's or the top bar's corner, with the drawing's: its place, its box, its type and its colours. The fixture's
// words and counts are not the drawing's (four stations, not nine), so nothing is compared that they decide: the width of a
// station's column, the width of a word, the height of a paragraph and what follows it.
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
import { launchAt } from '../support/resume.mjs';
import { NOW, inOutline, openOutline, serialSpace } from '../support/outline-views.mjs';
import { measureOutlineInApp, measureOutlineOnArtboard } from '../support/outline-views-design.mjs';

const OUT = process.env.GDD_EVIDENCE_DIR ? path.resolve(process.env.GDD_EVIDENCE_DIR) : mkdtempSync(path.join(tmpdir(), 'vivarium-outline-design-'));
const TYPE = ['family', 'size', 'weight', 'style', 'lineHeight', 'color', 'letterSpacing', 'transform'];
const BOX = ['background', 'border', 'radius', 'padding'];
const NEAR = 1;

/** One part: both are there, and the keys named are the same; `at` names the measures of place and size compared. */
function part(d, name, app, drawn, { keys = [], at = [] } = {}) {
  if (!app || !drawn) return d.ok(`${name} is shown in the app and in the drawing`, false, `app ${Boolean(app)}, drawing ${Boolean(drawn)}`);
  for (const key of at) d.near(`${name}: ${key}`, app[key], drawn[key], NEAR);
  for (const key of keys) d.equal(`${name}: ${key}`, app[key], drawn[key]);
}

function compareHead(d, app, drawn) {
  part(d, 'the line on top', app.eyebrow, drawn.eyebrow, { keys: TYPE, at: ['left', 'top', 'height'] });
  part(d, 'the title', app.title, drawn.title, { keys: TYPE, at: ['left', 'top', 'height'] });
  part(d, 'the work in one sentence', app.sum, drawn.sum, { keys: TYPE, at: ['left', 'top'] });
  part(d, 'a number', app.stat, drawn.stat, { keys: TYPE, at: ['height'] });
  part(d, "a number's word", app.statLabel, drawn.statLabel, { keys: TYPE });
  part(d, 'how much is published', app.progress, drawn.progress, { at: ['width', 'height'] });
}

/** A width that fills the column: the app's, plus its share of the pane's scrollbar, which the drawing does not have. */
function filling(d, name, app, drawn, share) {
  if (app && drawn) d.near(`${name}: width`, app.width + share, drawn.width, NEAR);
}

function compareCard(d, app, drawn) {
  part(d, 'the card', app.card, drawn.card, { keys: [...BOX, 'shadow'], at: ['left'] });
  filling(d, 'the card', app.card, drawn.card, app.scrollbar);
  part(d, "the card's heading", app.cardHeading, drawn.cardHeading, { keys: TYPE, at: ['left', 'height'] });
  part(d, 'the legend', app.legend, drawn.legend, { keys: [...TYPE, 'gap'] });
  part(d, "a state's shape", app.shape, drawn.shape, { keys: ['background', 'border', 'radius'], at: ['width', 'height'] });
  part(d, 'a point of view', app.pov, drawn.pov, { keys: [...TYPE, 'background', 'radius', 'padding'], at: ['height'] });
  part(d, '«Hilos que se ven»', app.linesButton, drawn.linesButton, { at: ['height'] });
  part(d, "a row's label", app.label, drawn.label, { keys: TYPE, at: ['left', 'width'] });
  part(d, "a row's name", app.labelName, drawn.labelName, { keys: TYPE });
  part(d, 'a stop', app.stop, drawn.stop, { keys: ['padding'] });
  for (const name of ['dotPublished', 'dotDraft', 'dotToWrite']) part(d, name, app[name], drawn[name], { keys: [...BOX, 'shadow', 'size', 'weight', 'color'], at: ['width', 'height'] });
  part(d, '«Estás aquí»', app.here, drawn.here, { keys: TYPE, at: ['height'] });
  part(d, 'the open station', app.selected, drawn.selected, { keys: ['background', 'radius'] });
  part(d, "a station's name", app.stationName, drawn.stationName, { keys: TYPE });
  part(d, "a station's day", app.stationDay, drawn.stationDay, { keys: TYPE, at: ['height'] });
  part(d, 'a row', app.row, drawn.row, { keys: ['borderTop', 'padding'] });
}

function compareRows(d, app, drawn) {
  part(d, 'a chapter', app.chapter, drawn.chapter, { keys: [...TYPE, 'background', 'radius', 'padding'], at: ['height'] });
  part(d, 'a chapter of the other point of view', app.chapterOther, drawn.chapterOther, { keys: ['background', 'color'] });
  part(d, "who tells an eve", app.eve, drawn.eve, { keys: TYPE });
  part(d, '«sin decidir»', app.undecided, drawn.undecided, { keys: TYPE });
  part(d, "the centre line's run", app.lane, drawn.lane, { at: ['height'] });
  part(d, "a mark of the centre line", app.markCentre, drawn.markCentre, { keys: ['background', 'radius'], at: ['width', 'height'] });
  part(d, 'a mark of another line', app.mark, drawn.mark, { keys: ['background', 'radius'], at: ['width', 'height'] });
  part(d, 'a key moment', app.key, drawn.key, { keys: ['background', 'color', 'radius'], at: ['width', 'height'] });
  for (const name of ['square', 'squareDraft', 'squareToWrite']) part(d, name, app[name], drawn[name], { keys: ['background', 'backgroundImage', 'border', 'radius'], at: ['width', 'height'] });
}

function compareStrip(d, app, drawn) {
  part(d, "the open station's heading", app.section, drawn.section, { keys: TYPE, at: ['left', 'height'] });
  part(d, 'its days', app.sectionMeta, drawn.sectionMeta, { keys: TYPE });
  part(d, '«Cómo leerla»', app.sectionButton, drawn.sectionButton, { at: ['height'] });
  part(d, 'the parts', app.strip, drawn.strip, { keys: ['gap'], at: ['left'] });
  filling(d, 'the parts', app.strip, drawn.strip, app.scrollbar);
  part(d, 'a published part', app.unit, drawn.unit, { keys: [...BOX, 'gap'] });
  filling(d, 'a published part', app.unit, drawn.unit, app.scrollbar / 7);
  part(d, 'the part being written', app.unitCurrent, drawn.unitCurrent, { keys: [...BOX, 'shadow'] });
  part(d, "a part's name", app.unitName, drawn.unitName, { keys: TYPE, at: ['height'] });
  part(d, "a part's point of view", app.unitPov, drawn.unitPov, { keys: ['background', 'color', 'size'] });
  part(d, "a part's line", app.unitLine, drawn.unitLine, { keys: TYPE });
  part(d, "a part's foot", app.unitFoot, drawn.unitFoot, { keys: [...TYPE, 'gap'], at: ['height'] });
}

function compareBoard(d, app, drawn) {
  part(d, 'the top bar', app.top, drawn.top, { keys: [...BOX, 'borderBottom', 'gap'], at: ['height'] });
  part(d, 'the title', app.title, drawn.title, { keys: TYPE, at: ['left', 'top', 'height'] });
  part(d, 'what dragging does', app.hint, drawn.hint, { keys: TYPE, at: ['height'] });
  part(d, '«Color por»', app.segment, drawn.segment, { keys: ['background', 'radius', 'padding'], at: ['width', 'height'] });
  part(d, 'the colour chosen', app.segmentOn, drawn.segmentOn, { keys: ['background', 'shadow', ...TYPE] });
  part(d, '«Ocultar publicadas»', app.chip, drawn.chip, { keys: [...TYPE, 'background', 'radius', 'padding'], at: ['height'] });
  part(d, 'the board', app.board, drawn.board, { keys: ['padding', 'gap'], at: ['left', 'top'] });
  part(d, 'a column', app.column, drawn.column, { keys: ['gap'], at: ['left', 'top', 'width'] });
  part(d, "a column's head", app.columnHead, drawn.columnHead, { keys: ['gap', 'padding'], at: ['height'] });
  part(d, "a column's name", app.columnName, drawn.columnName, { keys: TYPE });
  part(d, "a column's day and parts", app.columnMeta, drawn.columnMeta, { keys: TYPE });
  part(d, "a column's number", app.columnNumber, drawn.columnNumber, { keys: ['background', 'color', 'radius', 'size', 'weight'], at: ['width', 'height'] });
  part(d, 'a caption', app.caption, drawn.caption, { keys: [...TYPE, 'padding'], at: ['height'] });
  part(d, "a caption's point of view", app.captionPov, drawn.captionPov, { keys: ['background', 'color'] });
  part(d, 'a published card', app.card, drawn.card, { keys: [...BOX, 'borderTop'], at: ['width'] });
  part(d, "an eve's card", app.cardEve, drawn.cardEve, { keys: ['border'] });
  part(d, "a card's name", app.cardName, drawn.cardName, { keys: TYPE, at: ['height'] });
  part(d, "a card's state", app.cardState, drawn.cardState, { keys: ['background', 'border'], at: ['width', 'height'] });
  part(d, "a card's line", app.cardLine, drawn.cardLine, { keys: TYPE });
  part(d, 'initials', app.initials, drawn.initials, { keys: ['background', 'color', 'size', 'weight', 'radius'], at: ['width', 'height'] });
  part(d, 'the card being written', app.cardCurrent, drawn.cardCurrent, { keys: ['shadow', 'border', 'borderTop'] });
  part(d, 'a card to write', app.cardToWrite, drawn.cardToWrite, { keys: ['background', 'borderTop', 'border'] });
  part(d, '«Añadir parte»', app.add, drawn.add, { keys: [...TYPE, 'padding', 'radius', 'gap'], at: ['height'] });
}

async function withRun(appearance, artboard, run) {
  mkdirSync(OUT, { recursive: true });
  const renderer = await artboardRenderer();
  const space = serialSpace();
  const app = await launchAt(space, NOW, { appearance });
  try {
    const { page: drawing } = await renderer.render(artboard);
    const { browser } = app;
    await sizeViewport(browser, 1440, 900);
    await openOutline(browser);
    const scheme = await browser.execute('return matchMedia("(prefers-color-scheme: dark)").matches');
    assert.equal(scheme, appearance === 'dark', 'the web view is in the asked appearance');
    await eventually(() => browser.execute('return document.fonts.status'), (s) => s === 'loaded', { timeout: 10_000, message: 'the fonts finishing loading' });
    await run(browser, drawing);
  } finally {
    await app.close();
    await renderer.close();
    removeSpace(space);
  }
}

for (const [appearance, artboard] of [['light', 'DocEscaleta'], ['dark', 'OscuroDocEscaleta']]) {
  test(`outline-view-design-1 · in the ${appearance} appearance at 1440×900, the Recorrido matches ${artboard}.dc.html in place, sizes, type and colours`, async (t) => {
    await withRun(appearance, artboard, async (browser, drawing) => {
      const drawn = await measureOutlineOnArtboard(drawing, 'recorrido');
      assert.ok(drawn && drawn.card && drawn.stop && drawn.unit, `the artboard ${artboard} does not draw the Recorrido`);
      writeFileSync(path.join(OUT, `outline-design-1-${appearance}-artboard.png`), await drawing.screenshot({ type: 'png' }));
      await sleep(400);
      writeFileSync(path.join(OUT, `outline-design-1-${appearance}-app.png`), Buffer.from(await browser.takeScreenshot(), 'base64'));
      t.diagnostic(`screenshots for the reviewer and the person: ${OUT}`);
      const app = await measureOutlineInApp(browser, 'recorrido');
      const d = new Differences(`the Recorrido in the ${appearance} appearance does not match ${artboard}.dc.html`);
      compareHead(d, app, drawn);
      compareCard(d, app, drawn);
      compareRows(d, app, drawn);
      compareStrip(d, app, drawn);
      d.assertNone();
    });
  });
}

test('outline-view-design-2 · at 1440×900, the Tablero matches DocEscaletaTablero.dc.html in place, sizes, type and colours', async (t) => {
  await withRun('light', 'DocEscaletaTablero', async (browser, drawing) => {
    const drawn = await measureOutlineOnArtboard(drawing, 'tablero');
    assert.ok(drawn && drawn.top && drawn.card, 'the artboard DocEscaletaTablero does not draw the Tablero');
    writeFileSync(path.join(OUT, 'outline-design-2-artboard.png'), await drawing.screenshot({ type: 'png' }));
    await inOutline(browser, 'press', 'Abrir en el tablero');
    await eventually(() => inOutline(browser, 'board'), (view) => view !== null && view.columns.length === 4, { message: 'the Tablero' });
    await sleep(400);
    writeFileSync(path.join(OUT, 'outline-design-2-app.png'), Buffer.from(await browser.takeScreenshot(), 'base64'));
    t.diagnostic(`screenshots for the reviewer and the person: ${OUT}`);
    const d = new Differences('the Tablero does not match DocEscaletaTablero.dc.html');
    compareBoard(d, await measureOutlineInApp(browser, 'tablero'), drawn);
    d.assertNone();
  });
});
