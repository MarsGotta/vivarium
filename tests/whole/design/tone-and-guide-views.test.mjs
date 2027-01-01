// gdd:tone-view-design — The Tono's Vista matches the board that draws it, light and dark: "DocTono.dc.html" and its dark
// wrapper "OscuroDocTono.dc.html", with the three layers, the four dials, the heads and the two lists.
// gdd:guide-view-design — The guide's Vista matches "DocGuia.dc.html" and "OscuroDocGuia.dc.html", with what is practised,
// the side boxes, the list before publishing and what is settled.
//
// Each test renders the artboard in WebKit at 1440×900, opens the fixture's Tono or guide in the app in the appearance asked
// through VIVARIUM_DEBUG_APPEARANCE with a 1440×900 web view, and compares each part, from the corner of the view's first
// grid, with the drawing's: its place, its box, its type and its colours. The fixture's words are not the drawing's, so
// nothing is compared that the length of a sentence decides (the width of a word, the height of a paragraph and what follows
// it). Then a line is written where it is («Escribir en su sitio», ComoSeUsa), with its name or its mark still beside it, and every
// word has its room in the narrowest window, at its usual size and at the largest.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { removeSpace } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, openWork, page } from '../support/ui.mjs';
import { launchAt } from '../support/resume.mjs';
import { closeInPlace, fitsInTheNarrowest, openInPlace, standing } from '../support/in-place.mjs';
import { inToneGuide, toneGuideSpace } from '../support/tone-guide.mjs';
import { measureGuideInApp, measureGuideOnArtboard, measureToneInApp, measureToneOnArtboard } from '../support/tone-guide-design.mjs';

const OUT = process.env.GDD_EVIDENCE_DIR ? path.resolve(process.env.GDD_EVIDENCE_DIR) : mkdtempSync(path.join(tmpdir(), 'vivarium-tone-guide-'));
const NOW = new Date(2026, 11, 19, 10, 0, 0);
const TYPE = ['family', 'size', 'weight', 'style', 'lineHeight', 'color', 'letterSpacing', 'transform'];
const BOX = ['background', 'border', 'radius', 'padding'];
const NEAR = 1;

/** One part: both are there, and the keys named are the same; `at` names the measures of place and size compared. */
function part(d, name, app, drawn, { keys = [], at = [] } = {}) {
  if (!app || !drawn) return d.ok(`${name} is shown in the app and in the drawing`, false, `app ${Boolean(app)}, drawing ${Boolean(drawn)}`);
  for (const key of at) d.near(`${name}: ${key}`, app[key], drawn[key], NEAR);
  for (const key of keys) d.equal(`${name}: ${key}`, app[key], drawn[key]);
}

function compareTone(app, drawn, what) {
  const d = new Differences(what);
  part(d, 'the line on top', app.bar, drawn.bar, { keys: TYPE, at: ['left', 'height'] });
  part(d, 'the title', app.title, drawn.title, { keys: TYPE, at: ['left', 'height'] });
  part(d, 'the top grid', app.top, drawn.top, { keys: ['columns', 'gap'], at: ['width'] });
  part(d, 'the layers', app.layersBox, drawn.layersBox, { keys: BOX, at: ['left', 'top', 'width'] });
  part(d, "the layers' heading", app.layersHeading, drawn.layersHeading, { keys: TYPE, at: ['left', 'top', 'height'] });
  part(d, "the layers' hint", app.layersHint, drawn.layersHint, { keys: TYPE });
  part(d, 'the three layers', app.layers, drawn.layers, { keys: ['gap'], at: ['left', 'top', 'width'] });
  part(d, 'the current layer', app.layer, drawn.layer, { keys: [...BOX, 'shadow'], at: ['left', 'top', 'width', 'height'] });
  // The line of «Tu voz» names the space, whose name is the fixture's: its height is the words'.
  part(d, 'another layer', app.otherLayer, drawn.otherLayer, { keys: BOX, at: ['top', 'width'] });
  part(d, "a layer's name", app.layerName, drawn.layerName, { keys: TYPE });
  part(d, "a layer's line", app.layerLine, drawn.layerLine, { keys: TYPE });
  part(d, "a layer's icon", app.layerIcon, drawn.layerIcon, { keys: ['color'], at: ['width', 'height'] });
  part(d, 'the dials', app.dialsBox, drawn.dialsBox, { keys: BOX, at: ['left', 'top', 'width'] });
  part(d, 'the grid of dials', app.dials, drawn.dials, { keys: ['columns', 'gap'], at: ['left', 'top', 'width'] });
  part(d, "a dial's name", app.dialName, drawn.dialName, { keys: TYPE, at: ['left', 'top', 'height'] });
  part(d, "a dial's track", app.track, drawn.track, { keys: ['background', 'radius'], at: ['left', 'top', 'width', 'height'] });
  part(d, "a dial's thumb", app.thumb, drawn.thumb, { keys: ['background', 'radius', 'shadow'], at: ['width', 'height'] });
  part(d, "a dial's fill", app.fill, drawn.fill, { keys: ['background', 'radius'], at: ['height'] });
  part(d, "a dial's ends", app.ends, drawn.ends, { keys: TYPE, at: ['left', 'top', 'width', 'height'] });
  part(d, "a dial's sentence", app.dialText, drawn.dialText, { keys: TYPE, at: ['left', 'top'] });
  part(d, "the heads' heading", app.headsHeading, drawn.headsHeading, { keys: TYPE, at: ['left', 'height'] });
  part(d, 'the grid of heads', app.heads, drawn.heads, { keys: ['columns', 'gap'], at: ['left', 'width'] });
  part(d, 'a head', app.head, drawn.head, { keys: [...BOX, 'borderTop'], at: ['left', 'width'] });
  part(d, "a head's name", app.headName, drawn.headName, { keys: [...TYPE, 'gap'], at: ['height'] });
  part(d, "a head's initials", app.initials, drawn.initials, { keys: ['background', 'color', 'size', 'weight', 'radius'], at: ['width', 'height'] });
  part(d, "a head's lines", app.headLines, drawn.headLines, { keys: [...TYPE, 'gap'] });
  part(d, "a head's line", app.headLine, drawn.headLine, { keys: [...TYPE, 'gap'] });
  part(d, "a line's check", app.headIcon, drawn.headIcon, { keys: ['color'], at: ['width', 'height'] });
  part(d, "a head's example", app.example, drawn.example, { keys: [...TYPE, ...BOX] });
  part(d, 'the heading of sí and nunca', app.rulesHeading, drawn.rulesHeading, { keys: TYPE, at: ['left', 'height'] });
  part(d, 'the two lists', app.lists, drawn.lists, { keys: ['columns', 'gap'], at: ['left', 'width'] });
  part(d, 'a list', app.list, drawn.list, { keys: BOX, at: ['left', 'width'] });
  part(d, '«Sí»', app.yes, drawn.yes, { keys: [...TYPE, 'gap'], at: ['height'] });
  part(d, '«Nunca»', app.never, drawn.never, { keys: [...TYPE, 'gap'], at: ['height'] });
  part(d, 'a rule', app.rule, drawn.rule, { keys: [...TYPE, 'padding', 'gap'] });
  part(d, "a rule's count", app.count, drawn.count, { keys: TYPE });
  d.assertNone();
}

function compareGuide(app, drawn, what) {
  const d = new Differences(what);
  part(d, 'the line on top', app.bar, drawn.bar, { keys: TYPE, at: ['left', 'height'] });
  part(d, 'the title', app.title, drawn.title, { keys: TYPE, at: ['left', 'height'] });
  part(d, 'the grid of now', app.now, drawn.now, { keys: ['columns', 'gap'], at: ['width'] });
  part(d, 'what is practised', app.focus, drawn.focus, { keys: [...BOX, 'gap'], at: ['left', 'top', 'width'] });
  part(d, 'its eyebrow', app.eyebrow, drawn.eyebrow, { keys: TYPE, at: ['left', 'top', 'height'] });
  part(d, 'its name', app.practised, drawn.practised, { keys: TYPE, at: ['left', 'top', 'height'] });
  part(d, 'its sentence', app.sentence, drawn.sentence, { keys: TYPE, at: ['left', 'top'] });
  part(d, 'the examples', app.examples, drawn.examples, { keys: ['columns', 'gap'], at: ['left', 'width'] });
  part(d, 'an example', app.example, drawn.example, { keys: [...TYPE, ...BOX] });
  part(d, "an example's label", app.exampleLabel, drawn.exampleLabel, { keys: [...TYPE, 'gap'], at: ['height'] });
  part(d, 'the trace', app.trace, drawn.trace, { keys: [...TYPE, 'gap', 'padding'], at: ['left', 'width'] });
  part(d, 'its squares', app.squares, drawn.squares, { keys: ['gap'], at: ['height'] });
  part(d, 'a full square', app.squareOn, drawn.squareOn, { keys: ['background', 'radius', 'shadow'], at: ['width', 'height'] });
  part(d, 'an empty square', app.squareOff, drawn.squareOff, { keys: ['background', 'radius', 'shadow'], at: ['width', 'height'] });
  part(d, 'the side', app.side, drawn.side, { keys: ['gap'], at: ['left', 'top', 'width'] });
  part(d, 'what else is practised', app.second, drawn.second, { keys: BOX, at: ['left', 'top', 'width'] });
  part(d, 'its eyebrow', app.secondEyebrow, drawn.secondEyebrow, { keys: TYPE, at: ['height'] });
  part(d, 'its name', app.secondTitle, drawn.secondTitle, { keys: TYPE, at: ['height'] });
  part(d, 'its sentence', app.secondText, drawn.secondText, { keys: TYPE });
  part(d, "the reader's words", app.quote, drawn.quote, { keys: BOX, at: ['left', 'width'] });
  part(d, 'the words quoted', app.quoted, drawn.quoted, { keys: TYPE });
  part(d, 'who said them', app.who, drawn.who, { keys: TYPE });
  part(d, 'the two boxes below', app.cols, drawn.cols, { keys: ['columns', 'gap'], at: ['left', 'width'] });
  part(d, 'the list before publishing', app.checklistBox, drawn.checklistBox, { keys: BOX, at: ['left', 'width'] });
  part(d, 'its heading', app.checklistHeading, drawn.checklistHeading, { keys: TYPE, at: ['height'] });
  part(d, 'an item', app.check, drawn.check, { keys: [...TYPE, 'borderTop', 'padding', 'gap'] });
  part(d, "an item's note", app.checkNote, drawn.checkNote, { keys: TYPE });
  part(d, 'what is settled', app.history, drawn.history, { at: ['width'] });
  // Its last column is as wide as the months it says: only the dot's column and the spacing are the board's own.
  part(d, 'a line of it', app.historyItem, drawn.historyItem, { keys: [...TYPE, 'gap', 'padding'], at: ['width'] });
  part(d, 'the dot of what is in course', app.dotOpen, drawn.dotOpen, { keys: ['background', 'border', 'radius'], at: ['width', 'height'] });
  part(d, 'the dot of what settled', app.dotDone, drawn.dotDone, { keys: ['background', 'border', 'radius'], at: ['width', 'height'] });
  part(d, 'its state', app.historyState, drawn.historyState, { keys: TYPE });
  part(d, 'its months', app.historyWhen, drawn.historyWhen, { keys: TYPE });
  d.assertNone();
}

async function shot(browser, name) {
  await eventually(() => browser.execute('return document.fonts.status'), (s) => s === 'loaded', { timeout: 10_000, message: 'the fonts finishing loading' });
  await sleep(400);
  writeFileSync(path.join(OUT, name), Buffer.from(await browser.takeScreenshot(), 'base64'));
}

const heightOver = (browser, upper, lower) => browser.execute((above, below) =>
  document.querySelector(below).getBoundingClientRect().top - document.querySelector(above).getBoundingClientRect().bottom, upper, lower);

/** A line written in its place: its words do not move, nor does what the view draws beside them. */
async function writtenBeside(browser, line, words, beside) {
  const place = async (written) => [await standing(browser, `${line} ${written}`), await browser.execute((selector) => {
    const { left, top, width, height } = document.querySelector(selector).getBoundingClientRect();
    return { left, top: top + document.querySelector(selector).closest('main').scrollTop, width, height };
  }, `${line} ${beside}`)];
  const before = await place(words);
  await openInPlace(browser, line);
  assert.deepEqual(await place('.vv-prose'), before, `${line} moved, or lost its ${beside}, when it opened`);
  await closeInPlace(browser);
}

for (const [appearance, artboard] of [['light', 'DocTono'], ['dark', 'OscuroDocTono']]) {
  test(`tone-view-design · in the ${appearance} appearance at 1440×900, the Tono's Vista matches ${artboard}.dc.html in place, sizes, type and colours`, async (t) => {
    mkdirSync(OUT, { recursive: true });
    const renderer = await artboardRenderer();
    const space = toneGuideSpace();
    const app = await launchAt(space, NOW, { appearance });
    try {
      const { page: drawing } = await renderer.render(artboard);
      const drawn = await measureToneOnArtboard(drawing);
      assert.ok(drawn && drawn.top && drawn.head && drawn.list, `the artboard ${artboard} does not draw the Tono`);
      writeFileSync(path.join(OUT, `tone-view-design-${appearance}-artboard.png`), await drawing.screenshot({ type: 'png' }));
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openWork(browser);
      await page(browser, 'click', 'Raíces', 'navigator');
      await sleep(200);
      await page(browser, 'click', 'Tono', 'navigator');
      await eventually(() => inToneGuide(browser, 'tone'), (tone) => tone && tone.heads.length > 0, { message: 'the Tono in its Vista' });
      await shot(browser, `tone-view-design-${appearance}-app.png`);
      t.diagnostic(`screenshots for the reviewer and the person: ${OUT}`);
      compareTone(await measureToneInApp(browser), drawn, `the Tono's Vista in the ${appearance} appearance does not match ${artboard}.dc.html`);
      await writtenBeside(browser, '.dn-list', 'ul', 'h3');
      await inToneGuide(browser, 'pressOnDial', 'Humor', 'Añadir');
      await eventually(() => browser.execute(() => Boolean(document.querySelector('.dn-dial .vv-in-place-editor .vv-prose'))), Boolean, { message: 'the new sentence open in place' });
      assert.ok(await heightOver(browser, '.dn-dial:has(.vv-in-place-editor) .dn-ends', '.dn-dial .vv-in-place-editor .vv-prose') >= 0, 'the field of a new sentence covers the ends of its dial');
      await closeInPlace(browser);
      await fitsInTheNarrowest(browser, 'vv-doc-tone-view');
    } finally {
      await app.close();
      await renderer.close();
      removeSpace(space);
    }
  });
}

for (const [appearance, artboard] of [['light', 'DocGuia'], ['dark', 'OscuroDocGuia']]) {
  test(`guide-view-design · in the ${appearance} appearance at 1440×900, the guide's Vista matches ${artboard}.dc.html in place, sizes, type and colours`, async (t) => {
    mkdirSync(OUT, { recursive: true });
    const renderer = await artboardRenderer();
    const space = toneGuideSpace();
    const app = await launchAt(space, NOW, { appearance });
    try {
      const { page: drawing } = await renderer.render(artboard);
      const drawn = await measureGuideOnArtboard(drawing);
      assert.ok(drawn && drawn.now && drawn.focus && drawn.history, `the artboard ${artboard} does not draw the guide`);
      writeFileSync(path.join(OUT, `guide-view-design-${appearance}-artboard.png`), await drawing.screenshot({ type: 'png' }));
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openWork(browser);
      await chooseFromSpaceMenu(browser, 'Guía de práctica');
      await eventually(() => inToneGuide(browser, 'guide'), (guide) => guide && guide.practised, { message: 'the guide in its Vista' });
      await shot(browser, `guide-view-design-${appearance}-app.png`);
      t.diagnostic(`screenshots for the reviewer and the person: ${OUT}`);
      compareGuide(await measureGuideInApp(browser), drawn, `the guide's Vista in the ${appearance} appearance does not match ${artboard}.dc.html`);
      await writtenBeside(browser, '.dg-hist li', 'div', 'i');
      await fitsInTheNarrowest(browser, 'vv-doc-guide-view');
      assert.match((await standing(browser, 'vv-doc-notes .note')).type, / 44px 60px$/, 'a heading of the text keeps its size when the words are twice as large');
    } finally {
      await app.close();
      await renderer.close();
      removeSpace(space);
    }
  });
}
