// gdd:where-view-design — «Dónde estamos» as a view matches the boards that draw it: "DocDonde.dc.html" (light) and
// "OscuroDocDonde.dc.html" (dark), de-identified in design/canvas with Tidewater's names.
//
// Each test renders the artboard in WebKit at 1440×900, opens the fixture's Cuaderno › Dónde estamos in the app in the
// appearance asked through VIVARIUM_DEBUG_APPEARANCE with a 1440×900 web view, and compares each part, from the corner of
// the view, with the drawing's: its box, its type, its colours. Words are not compared, nor the width of a word, because
// the drawing is rendered without the fonts the app ships and says other things; the grid's columns, the heights, the
// paddings and the shapes are. Then something pending is pressed: its detail stands at the right, as "ComoSeUsa.dc.html" says, with
// the width of `.vv-side` ("design/canvas/vivarium.css"), however long the sentence it quotes is.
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
import { fitsInTheNarrowest } from '../support/in-place.mjs';
import { measureInApp, measureOnArtboard } from '../support/where-design.mjs';
import { inWhere, openWhere, whereSpace } from '../support/where-we-are.mjs';

const OUT = process.env.GDD_EVIDENCE_DIR ? path.resolve(process.env.GDD_EVIDENCE_DIR) : mkdtempSync(path.join(tmpdir(), 'vivarium-where-view-'));
const TYPE = ['family', 'size', 'weight', 'lineHeight', 'color', 'letterSpacing'];
const SURFACE = ['background', 'border', 'radius'];
const NEAR = 1;

/** One part: both are there, the box keys are within a point, and the other keys are the same. */
function part(d, name, app, drawn, { keys = [], box = ['top', 'height'] } = {}) {
  if (!app || !drawn) return d.ok(`${name} is shown in the app and in the drawing`, false, `app ${Boolean(app)}, drawing ${Boolean(drawn)}`);
  for (const key of box) d.near(`${name}: ${key}`, app[key], drawn[key], NEAR);
  for (const key of keys) d.equal(`${name}: ${key}`, app[key], drawn[key]);
}

/** The head of the page and the two cards of the hero. */
function compareHead(d, app, drawn) {
  d.near('the view: its width', app.wrapWidth, drawn.wrapWidth, NEAR);
  d.near('the view: where it starts, under the title bar', app.wrapTop, drawn.wrapTop, NEAR);
  part(d, 'the line over the day', app.bar, drawn.bar, { keys: TYPE, box: ['left', 'top', 'height'] });
  part(d, 'its pin', app.pin, drawn.pin, { keys: ['color'], box: ['left', 'top', 'width', 'height'] });
  part(d, 'the day', app.day, drawn.day, { keys: TYPE, box: ['left', 'top', 'height'] });
  part(d, 'the hero', app.hero, drawn.hero, { keys: ['columns', 'gap'], box: ['top'] });
  part(d, '«Hoy toca»', app.next, drawn.next, { keys: SURFACE, box: ['left', 'top', 'width', 'height'] });
  part(d, '«Hoy toca»: its eyebrow', app.nextEyebrow, drawn.nextEyebrow, { keys: TYPE, box: ['left', 'top', 'height'] });
  part(d, '«Hoy toca»: the part', app.nextTitle, drawn.nextTitle, { keys: TYPE, box: ['left', 'top', 'height'] });
  part(d, '«Hoy toca»: its line', app.nextLine, drawn.nextLine, { keys: TYPE, box: ['left', 'top'] });
  part(d, '«Seguir escribiendo»', app.keepWriting, drawn.keepWriting, { box: ['left', 'top', 'height'] });
  part(d, 'the words', app.words, drawn.words, { keys: TYPE, box: ['top', 'height'] });
  part(d, '«La temporada»', app.season, drawn.season, { keys: SURFACE, box: ['left', 'top', 'width'] });
  part(d, '«La temporada»: its heading', app.seasonTitle, drawn.seasonTitle, { keys: TYPE, box: ['left', 'top', 'height'] });
  part(d, '«La temporada»: «episodio … de …»', app.seasonMeta, drawn.seasonMeta, { keys: TYPE, box: ['top', 'height'] });
  part(d, 'the dots of the run', app.stops, drawn.stops, { box: ['left', 'top', 'width', 'height'] });
  for (const [name, key] of [['a stop that is out', 'stopOut'], ['the stop being written', 'stopNow'], ['a stop to come', 'stopAhead']]) {
    part(d, name, app[key], drawn[key], { keys: ['background', 'border', 'color', 'shadow', 'size', 'weight'], box: ['top', 'width', 'height'] });
  }
  part(d, 'the progress', app.progress, drawn.progress, { box: ['left', 'top', 'width', 'height'] });
  part(d, 'the figures', app.figures, drawn.figures, { keys: ['columns'], box: ['left', 'top', 'width'] });
  part(d, '«Esta semana»', app.figureTerm, drawn.figureTerm, { keys: [...TYPE, 'border'], box: ['top', 'height'] });
  part(d, 'its figure', app.figureValue, drawn.figureValue, { keys: [...TYPE, 'border'], box: ['top', 'height'] });
}

/** The calendar, the week and what is pending. */
function compareBody(d, app, drawn) {
  part(d, 'the calendar', app.calendar, drawn.calendar, { keys: SURFACE, box: ['left', 'top', 'width', 'height'] });
  part(d, 'the calendar: its heading', app.calendarTitle, drawn.calendarTitle, { keys: TYPE, box: ['left', 'top', 'height'] });
  part(d, 'the buffer', app.buffer, drawn.buffer, { keys: ['background', 'color', 'size', 'radius'], box: ['top', 'height'] });
  part(d, 'the strip', app.strip, drawn.strip, { box: ['left', 'top', 'width', 'height'] });
  part(d, 'a day out', app.dayOut, drawn.dayOut, { box: ['top', 'height'] });
  part(d, 'a day out: its dot', app.dayOutDot, drawn.dayOutDot, { keys: ['background', 'border'], box: ['width', 'height'] });
  part(d, 'today', app.dayToday, drawn.dayToday, { keys: ['background', 'radius'], box: ['top', 'height'] });
  part(d, 'today: its number', app.dayTodayNumber, drawn.dayTodayNumber, { keys: TYPE });
  part(d, 'a planned day', app.dayPlanned, drawn.dayPlanned, { box: ['top', 'height'] });
  part(d, 'a planned day: its dot', app.dayPlannedDot, drawn.dayPlannedDot, { keys: ['background', 'border'], box: ['width', 'height'] });
  part(d, 'a weekday', app.dayLetter, drawn.dayLetter, { keys: TYPE });
  part(d, 'the lower grid', app.grid, drawn.grid, { keys: ['columns', 'gap'], box: ['top'] });
  part(d, '«Desde el …»', app.since, drawn.since, { keys: SURFACE, box: ['left', 'top', 'width'] });
  part(d, '«Desde el …»: its heading', app.sinceTitle, drawn.sinceTitle, { keys: TYPE, box: ['left', 'top', 'height'] });
  part(d, 'a line of the week', app.feedLine, drawn.feedLine, { keys: TYPE, box: ['left', 'top', 'height'] });
  part(d, 'its date', app.feedDate, drawn.feedDate, { keys: TYPE, box: ['left', 'width', 'top', 'height'] });
  part(d, 'its mark', app.feedMark, drawn.feedMark, { keys: ['background', 'shadow'], box: ['left', 'width', 'height'] });
  part(d, 'the mark of a decision', app.feedDecision, drawn.feedDecision, { keys: ['background'], box: ['width', 'height'] });
  part(d, 'the mark of what closed', app.feedClose, drawn.feedClose, { keys: ['background', 'border'], box: ['width', 'height'] });
  part(d, 'a pending row', app.item, drawn.item, { keys: ['background', 'radius'], box: ['left', 'top', 'width', 'height'] });
  part(d, 'its name', app.itemTitle, drawn.itemTitle, { keys: TYPE, box: ['top', 'height'] });
  part(d, 'its line', app.itemLine, drawn.itemLine, { keys: TYPE, box: ['top', 'height'] });
  part(d, 'its count', app.itemCount, drawn.itemCount, { keys: TYPE, box: ['height'] });
  // The note's height follows its words in the fonts each side has: a line more in the app's Literata is not a difference of design.
  part(d, 'the note', app.note, drawn.note, { keys: [...TYPE, 'border', 'radius'], box: ['left', 'top', 'width'] });
}

/** The detail of the decisions that wait, beside the page: how wide it is, how much of the view it leaves to the page, whether «Abrir» is
 *  in sight under the sentence it quotes, and how tall the two buttons of «Hoy toca» stand. */
async function detailBeside(browser) {
  await browser.execute(() => document.querySelector('.dw-item[data-pending="decisions"]').click());
  await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-where-we-are-view .vv-side .quote'))), Boolean, { message: 'the detail with its sentence' });
  return browser.execute(() => {
    const box = (selector) => document.querySelector(`vv-where-we-are-view${selector}`).getBoundingClientRect();
    const [view, page, side, way] = [box(''), box(' .dw-page'), box(' .vv-side'), box(' .vv-side .ways ki-button')];
    return {
      width: side.width, right: view.right - side.right, page: view.width - page.width, way: way.bottom < side.bottom,
      buttons: [...document.querySelectorAll('.next-actions ki-button')].map((button) => button.getBoundingClientRect().height),
    };
  });
}

for (const [appearance, artboard] of [['light', 'DocDonde'], ['dark', 'OscuroDocDonde']]) {
  test(`where-view-design · in the ${appearance} appearance at 1440×900, «Dónde estamos» matches ${artboard}.dc.html in place, sizes, type and colours`, async (t) => {
    mkdirSync(OUT, { recursive: true });
    const renderer = await artboardRenderer();
    const space = whereSpace();
    try {
      const { page: drawing } = await renderer.render(artboard);
      await inWhere(space, async ({ browser }) => {
        await sizeViewport(browser, 1440, 900);
        await openWhere(browser);
        const scheme = await browser.execute('return matchMedia("(prefers-color-scheme: dark)").matches');
        assert.equal(scheme, appearance === 'dark', 'the web view is in the asked appearance');
        await eventually(() => browser.execute('return document.fonts.status'), (status) => status === 'loaded', { timeout: 10_000, message: 'the fonts finishing loading' });
        await sleep(400);
        writeFileSync(path.join(OUT, `where-view-${appearance}-app.png`), Buffer.from(await browser.takeScreenshot(), 'base64'));
        t.diagnostic(`screenshots for the reviewer and the person: ${OUT}`);
        const app = await measureInApp(browser);
        // How many lines the figures take decides how tall both cards of the hero are: the drawing is given the app's two
        // figures, so that only the design differs.
        const figures = await browser.execute(() => [...document.querySelectorAll('vv-doc-where-view dd')].map((dd) => dd.textContent.trim()));
        await drawing.evaluate((said) => document.querySelectorAll('dd').forEach((dd, i) => { dd.textContent = said[i] ?? dd.textContent; }), figures);
        const drawn = await measureOnArtboard(drawing);
        assert.ok(drawn.next && drawn.calendar && drawn.note, `the artboard ${artboard} does not draw the view`);
        writeFileSync(path.join(OUT, `where-view-${appearance}-artboard.png`), await drawing.screenshot({ type: 'png' }));
        const d = new Differences(`«Dónde estamos» in the ${appearance} appearance does not match ${artboard}.dc.html`);
        compareHead(d, app, drawn);
        compareBody(d, app, drawn);
        d.assertNone();
        const line = drawn.keepWriting.height;
        assert.deepEqual(await detailBeside(browser), { width: 304, right: 0, page: 304, way: true, buttons: [line, line] }, 'the detail beside the page');
        await fitsInTheNarrowest(browser, 'vv-where-we-are-view');
      }, { appearance });
    } finally {
      await renderer.close();
      removeSpace(space);
    }
  });
}
