// gdd:docs-4 — The documents section of the navigator matches the design canvas: its heading "Árbol" with its "?", its four
// rows with their icons and names, and the tabs below them, as design/canvas/Main.dc.html (light) and OscuroMain.dc.html (dark)
// draw them through Navegador.dc.html.
//
// Each test renders the artboard in WebKit at 1440×900, then opens the work (which holds the four documents) in the app, in the
// appearance asked through VIVARIUM_DEBUG_APPEARANCE, with a 1440×900 web view and part 2 chosen, and compares each box (from the
// navigator's corner), the type, the colors and the icons with the drawing's. The width of a word is not compared, because the
// drawing is rendered without the fonts the app ships; the "?" is compared by its distance from the heading.
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { launchAt, readResume } from '../support/resume.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, expandAll, openBranch, openWork } from '../support/ui.mjs';
import { DOCUMENTS, measureInApp, measureOnArtboard, spaceWith } from '../support/work-documents.mjs';

const NAMES = DOCUMENTS.map((document) => document.name);
// Corrected for the owner's decision of 2026-12-12 (notebook-1): the app adds the Cuaderno after the four documents the
// drawing has, so everything below them sits one row (its height and the 1px gap) lower than in the drawing.
const ROW_GAP = 1;

/** The app's measures as if the Cuaderno row were not there: its rows are the drawing's, and what is below them moves up. */
function withoutNotebook(measured) {
  const notebook = measured.rows.at(-1);
  if (!notebook?.row) return measured;
  const shift = notebook.row.box.height + ROW_GAP;
  const up = (part) => (part ? { box: { ...part.box, top: part.box.top - shift } } : part);
  return { ...measured, rows: measured.rows.slice(0, -1), tabs: up(measured.tabs), firstTab: up(measured.firstTab) };
}
const OUT = process.env.GDD_EVIDENCE_DIR ? path.resolve(process.env.GDD_EVIDENCE_DIR) : mkdtempSync(path.join(tmpdir(), 'vivarium-docs-4-'));

/**
 * The foot of the navigator, as drawn, except for the row "Guía de práctica", which stays out until a screen of it exists:
 * the rows are compared from the bottom of the navigator, and the name above them from the first row.
 */
function compareFoot(d, app, drawn) {
  if (!app.foot.eyebrow || !drawn.foot.eyebrow) return d.ok('the name of the author space heads the foot in the app and in the drawing', false);
  for (const key of ['family', 'size', 'weight', 'color', 'transform', 'letterSpacing']) d.equal(`the foot's name: ${key}`, app.foot.eyebrow.type[key], drawn.foot.eyebrow.type[key]);
  d.near("the foot's name: left", app.foot.eyebrow.box.left, drawn.foot.eyebrow.box.left, 1);
  const [voice, settings] = app.foot.rows;
  const [drawnVoice, drawnSettings] = drawn.foot.rows;
  for (const [got, wanted] of [[voice, drawnVoice], [settings, drawnSettings]]) {
    if (!got.row || !wanted.row) {
      d.ok(`the row "${wanted.name}" is shown in the foot in the app and in the drawing`, false);
      continue;
    }
    const name = `the foot's row "${wanted.name}"`;
    for (const key of ['left', 'width', 'height']) d.near(`${name}: ${key}`, got.row.box[key], wanted.row.box[key], 1);
    for (const key of ['family', 'size', 'weight', 'color']) d.equal(`${name}: ${key}`, got.row.type[key], wanted.row.type[key]);
    d.equal(`${name}: icon`, got.icon?.name, wanted.icon?.name);
    d.equal(`${name}: icon color`, got.icon?.color, wanted.icon?.color);
  }
  if (voice.row && drawnVoice.row) d.near('the foot: "Tu voz" from the name', voice.row.box.top - app.foot.eyebrow.box.top, drawnVoice.row.box.top - drawn.foot.eyebrow.box.top, 1);
  if (settings.row && drawnSettings.row) d.near('the foot: "Ajustes" from the bottom of the navigator', settings.row.fromBottom, drawnSettings.row.fromBottom, 1);
}

/** The title bar's buttons that hide and show the navigator and the panel, as BarraTitulo draws them. */
function compareToggles(d, app, drawn) {
  for (const [name, side] of [['navigator', 'left'], ['panel', 'fromRight']]) {
    const got = app[name];
    const wanted = drawn[name];
    if (!got || !wanted) {
      d.ok(`the title bar's button for the ${name} is shown in the app and in the drawing`, false, `app ${Boolean(got)}, drawing ${Boolean(wanted)}`);
      continue;
    }
    d.near(`the ${name}'s button: ${side}`, got[side], wanted[side], 1);
    for (const key of ['top', 'width', 'height']) d.near(`the ${name}'s button: ${key}`, got[key], wanted[key], 1);
    d.equal(`the ${name}'s button: icon`, got.icon, wanted.icon);
  }
}

/** Every difference between the app's section and the drawing's, collected before failing. */
function compareSection(app, drawn, { what }) {
  const d = new Differences(what);
  d.ok('the navigator is on screen in the app', app.nav);
  d.ok('the navigator is on screen in the drawing', drawn.nav);
  if (!app.nav || !drawn.nav) return d.assertNone();
  d.near("the navigator's width", app.nav.width, drawn.nav.width, 1);
  d.equal("the navigator's padding", app.nav.padding, drawn.nav.padding);
  d.equal("the navigator's gap between its sections", app.nav.gap, drawn.nav.gap);
  const type = (name, a, b, keys = ['family', 'size', 'weight', 'color']) => {
    for (const key of keys) d.equal(`${name}: ${key}`, a.type[key], b.type[key]);
  };
  if (app.heading && drawn.heading) {
    for (const key of ['left', 'top', 'height']) d.near(`the heading "Árbol": ${key}`, app.heading.box[key], drawn.heading.box[key], 1);
    type('the heading "Árbol"', app.heading, drawn.heading, ['family', 'size', 'weight', 'color', 'transform', 'letterSpacing']);
  } else {
    d.ok('the heading "Árbol" is shown in the app and in the drawing', false, `app ${Boolean(app.heading)}, drawing ${Boolean(drawn.heading)}`);
  }
  if (app.help && drawn.help && app.heading && drawn.heading) {
    d.near('the "?": distance from the heading', app.help.box.left - (app.heading.box.left + app.heading.box.width), drawn.help.box.left - (drawn.heading.box.left + drawn.heading.box.width), 1);
    for (const key of ['top', 'width', 'height']) d.near(`the "?": ${key}`, app.help.box[key], drawn.help.box[key], 1);
  } else {
    d.ok('the "?" next to the heading is shown in the app and in the drawing', false, `app ${Boolean(app.help)}, drawing ${Boolean(drawn.help)}`);
  }
  for (const [at, wanted] of drawn.rows.entries()) {
    const got = app.rows[at];
    if (!got?.row || !wanted.row) {
      d.ok(`the row "${wanted.name}" is shown in the app and in the drawing`, false, `app ${Boolean(got?.row)}, drawing ${Boolean(wanted.row)}`);
      continue;
    }
    const name = `the row "${wanted.name}"`;
    for (const key of ['left', 'top', 'width', 'height']) d.near(`${name}: ${key}`, got.row.box[key], wanted.row.box[key], 1);
    type(name, got.row, wanted.row, ['family', 'size', 'weight', 'lineHeight', 'color']);
    for (const key of ['background', 'radius', 'padding', 'gap', 'display', 'alignItems']) d.equal(`${name}: ${key}`, got.row[key], wanted.row[key]);
    d.ok(`${name} has its icon in the app and in the drawing`, got.icon && wanted.icon);
    if (got.icon && wanted.icon) {
      d.equal(`${name}: icon`, got.icon.name, wanted.icon.name);
      for (const key of ['left', 'top', 'width', 'height']) d.near(`${name}: icon ${key}`, got.icon.box[key], wanted.icon.box[key], 1);
      d.equal(`${name}: icon color`, got.icon.color, wanted.icon.color);
    }
  }
  if (app.tabs && drawn.tabs) {
    for (const key of ['left', 'top', 'width']) d.near(`the tabs: ${key}`, app.tabs.box[key], drawn.tabs.box[key], 1);
  } else {
    d.ok('the tabs are shown in the app and in the drawing', false);
  }
  if (app.firstTab && drawn.firstTab) d.near('the tab "Ramas": top', app.firstTab.box.top, drawn.firstTab.box.top, 1);
  compareFoot(d, app, drawn);
  compareToggles(d, app.toggles, drawn.toggles);
  d.assertNone();
}

for (const [appearance, artboard] of [['light', 'Main'], ['dark', 'OscuroMain']]) {
  test(`docs-4 · in the ${appearance} appearance at 1440×900, the documents section matches ${artboard}.dc.html in place, sizes, type, colors, icons and copy`, async (t) => {
    mkdirSync(OUT, { recursive: true });
    const renderer = await artboardRenderer();
    const space = spaceWith(DOCUMENTS.map((document) => document.file));
    let app;
    try {
      const { page: drawing } = await renderer.render(artboard);
      const drawn = await measureOnArtboard(drawing, NAMES);
      assert.deepEqual(drawn.rows.map((row) => row.name), NAMES, `the artboard ${artboard} does not draw the four documents`);
      assert.equal(drawn.heading?.box ? 'Árbol' : null, 'Árbol', `the artboard ${artboard} does not draw the heading "Árbol"`);
      writeFileSync(path.join(OUT, `docs-4-${appearance}-artboard.png`), await drawing.screenshot({ type: 'png' }));

      app = await launchAt(space, new Date(2026, 11, 9, 22, 30, 0), { appearance });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openWork(browser);
      await expandAll(browser);
      await openBranch(browser, 'Parte (II)');
      await eventually(() => readResume(browser, null), (view) => view.offers.length === 0, { message: 'the resume offer gone once part 2 is chosen' });
      await eventually(() => browser.execute('return document.fonts.status'), (s) => s === 'loaded', { timeout: 10_000, message: 'the fonts finishing loading' });
      await sleep(400);
      writeFileSync(path.join(OUT, `docs-4-${appearance}-app.png`), Buffer.from(await browser.takeScreenshot(), 'base64'));
      t.diagnostic(`screenshots for the reviewer and the person: ${OUT}`);

      compareSection(withoutNotebook(await measureInApp(browser, [...NAMES, 'Cuaderno'])), drawn, { what: `the documents section in the ${appearance} appearance does not match ${artboard}.dc.html` });
    } finally {
      if (app) await app.close();
      await renderer.close();
      removeSpace(space);
    }
  });
}
