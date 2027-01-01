// gdd:docview-6 — The Semilla's Vista matches the design canvas, light and dark: "DocSemilla.dc.html" and
// "OscuroDocSemilla.dc.html" draw it with the hero, the question, the two people, the decision cards and the line at the foot.
//
// gdd:docview-10 — A text written where a view draws it stands as "ComoSeUsa.dc.html" draws «Escribir en su sitio»: the pencil that
// shows over it, the field, its ring and the line with its keys. Its words stay where they were, and in the narrowest window, with
// the words at their usual size or at the largest, each has its room.
//
// Each test renders the artboard in WebKit at 1440×900, opens the fixture's Semilla in the app in the appearance asked through
// VIVARIUM_DEBUG_APPEARANCE with a 1440×900 web view, and compares each part, from the hero's corner, with the drawing's: its
// place, its box, its type and its colours. The fixture's words are not the drawing's, so nothing is compared that the length
// of a sentence decides (the width of a word, the height of a paragraph and what follows it).
import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually, openWork, page } from '../support/ui.mjs';
import { launchAt } from '../support/resume.mjs';
import { inView, seededSpace } from '../support/document-views.mjs';
import { measureZeedInApp, measureZeedOnArtboard } from '../support/document-views-design.mjs';
import { closeInPlace, fitsInTheNarrowest, openInPlace, standing } from '../support/in-place.mjs';
import { matchesMeasures } from '../support/board-ruler.mjs';

const OUT = process.env.GDD_EVIDENCE_DIR ? path.resolve(process.env.GDD_EVIDENCE_DIR) : mkdtempSync(path.join(tmpdir(), 'vivarium-docview-6-'));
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

function compareView(app, drawn, what) {
  const d = new Differences(what);
  part(d, 'the line on top', app.bar, drawn.bar, { keys: TYPE, at: ['left', 'height'] });
  part(d, 'the hero', app.hero, drawn.hero, { keys: [...BOX, 'gap', 'columns'], at: ['width'] });
  part(d, 'the season', app.season, drawn.season, { keys: TYPE, at: ['left', 'top', 'height'] });
  part(d, 'the title', app.title, drawn.title, { keys: TYPE, at: ['left', 'top', 'height'] });
  part(d, 'the premise', app.premise, drawn.premise, { keys: TYPE, at: ['left', 'top'] });
  part(d, 'a root in the premise', app.mention, drawn.mention, { keys: ['color'] });
  part(d, 'the question', app.question, drawn.question, { keys: [...BOX, 'shadow'], at: ['left', 'top', 'width'] });
  part(d, "the question's eyebrow", app.questionEyebrow, drawn.questionEyebrow, { keys: TYPE, at: ['left', 'top', 'height'] });
  part(d, 'the question asked', app.questionText, drawn.questionText, { keys: TYPE, at: ['left', 'top'] });
  part(d, 'where it is answered', app.answered, drawn.answered, { keys: TYPE, at: ['left', 'height'] });
  part(d, "the people's heading", app.peopleHeading, drawn.peopleHeading, { keys: TYPE, at: ['left', 'height'] });
  part(d, 'the two people', app.duo, drawn.duo, { keys: ['columns', 'gap'], at: ['left', 'width'] });
  for (const [name, a, b] of [['the first person', app.person, drawn.person], ['the second person', app.personOther, drawn.personOther]]) {
    part(d, name, a, b, { keys: [...BOX, 'borderTop'], at: ['left', 'width'] });
  }
  part(d, "a person's initials", app.initials, drawn.initials, { keys: ['background', 'color', 'size', 'weight', 'radius'], at: ['width', 'height'] });
  part(d, "a person's name", app.personName, drawn.personName, { keys: TYPE, at: ['height'] });
  part(d, "a person's role", app.personRole, drawn.personRole, { keys: TYPE });
  part(d, 'what a person wants: its word', app.term, drawn.term, { keys: TYPE, at: ['width'] });
  // Both say it in one line: it takes the room of the card, and not of its longest word.
  part(d, 'what a person wants: what follows', app.said, drawn.said, { keys: TYPE, at: ['height'] });
  part(d, 'the sign between the two', app.swap, drawn.swap, { keys: ['background', 'color', 'radius'], at: ['width', 'height'] });
  part(d, "the decisions' heading", app.decisionsHeading, drawn.decisionsHeading, { keys: TYPE, at: ['left', 'height'] });
  part(d, 'how many are decided', app.count, drawn.count, { keys: TYPE });
  part(d, '«Añadir»', app.add, drawn.add, { at: ['height'] });
  part(d, 'the cards', app.grid, drawn.grid, { keys: ['columns', 'gap'], at: ['left', 'width'] });
  part(d, 'a decided card', app.card, drawn.card, { keys: BOX, at: ['left', 'width'] });
  part(d, "a decided card's name", app.cardTitle, drawn.cardTitle, { keys: TYPE });
  part(d, "a decided card's text", app.cardBody, drawn.cardBody, { keys: TYPE });
  part(d, "a decided card's foot", app.cardFoot, drawn.cardFoot, { keys: TYPE, at: ['height'] });
  part(d, '«Decidido»', app.cardOk, drawn.cardOk, { keys: TYPE });
  part(d, 'the card kept for the end', app.end, drawn.end, { keys: BOX, at: ['width'] });
  part(d, "its name, with the lock", app.endTitle, drawn.endTitle, { keys: TYPE });
  part(d, 'its foot', app.endFoot, drawn.endFoot, { keys: TYPE });
  part(d, 'the proposal', app.proposal, drawn.proposal, { keys: BOX, at: ['width'] });
  part(d, "the proposal's badge", app.proposalBadge, drawn.proposalBadge, { at: ['height'] });
  part(d, 'the line at the foot', app.leads, drawn.leads, { keys: TYPE, at: ['left', 'height'] });
  part(d, 'a lead', app.chip, drawn.chip, { keys: [...TYPE, 'background', 'radius', 'padding'], at: ['height'] });
  d.assertNone();
}

for (const [appearance, artboard] of [['light', 'DocSemilla'], ['dark', 'OscuroDocSemilla']]) {
  test(`docview-6 · in the ${appearance} appearance at 1440×900, the Semilla's Vista matches ${artboard}.dc.html in place, sizes, type and colours`, async (t) => {
    mkdirSync(OUT, { recursive: true });
    const renderer = await artboardRenderer();
    const space = seededSpace();
    const app = await launchAt(space, NOW, { appearance });
    try {
      const { page: drawing } = await renderer.render(artboard);
      const drawn = await measureZeedOnArtboard(drawing);
      assert.ok(drawn && drawn.hero && drawn.card && drawn.proposal, `the artboard ${artboard} does not draw the Semilla`);
      writeFileSync(path.join(OUT, `docview-6-${appearance}-artboard.png`), await drawing.screenshot({ type: 'png' }));
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openWork(browser);
      await page(browser, 'click', 'Raíces', 'navigator');
      await sleep(200);
      await page(browser, 'click', 'Semilla', 'navigator');
      await eventually(() => inView(browser, 'read'), (view) => view.view === 'vv-doc-zeed-view' && view.cards.length > 0, { message: 'the Semilla in its Vista' });
      const scheme = await browser.execute('return matchMedia("(prefers-color-scheme: dark)").matches');
      assert.equal(scheme, appearance === 'dark', 'the web view is in the asked appearance');
      await eventually(() => browser.execute('return document.fonts.status'), (s) => s === 'loaded', { timeout: 10_000, message: 'the fonts finishing loading' });
      await sleep(400);
      writeFileSync(path.join(OUT, `docview-6-${appearance}-app.png`), Buffer.from(await browser.takeScreenshot(), 'base64'));
      t.diagnostic(`screenshots for the reviewer and the person: ${OUT}`);
      compareView(await measureZeedInApp(browser), drawn, `the Semilla's Vista in the ${appearance} appearance does not match ${artboard}.dc.html`);
    } finally {
      await app.close();
      await renderer.close();
      removeSpace(space);
    }
  });
}

/** The field a text is written in, and the line with its keys. */
function writing({ look, below, words }, { field, keys }) {
  const box = document.querySelector(field);
  const line = document.querySelector(keys);
  return {
    'the field': look(box, 'borderTopWidth', 'borderTopStyle', 'borderTopColor', 'borderTopLeftRadius', 'boxShadow', 'paddingTop', 'paddingLeft'),
    'its words': look(box, 'color'),
    'the keys': `${words(line).toString().trim()} · ${look(line, 'fontSize', 'color')}`,
    'the keys, under the field': below(box, words(line)),
  };
}

const keysLook = (browser) => browser.execute(() => {
  const { fontSize, color } = getComputedStyle(document.querySelector('.vv-in-place-writing > .vv-meta'));
  return `${fontSize} ${color}`;
});

for (const appearance of ['light', 'dark']) {
  test(`docview-10 · a text written in its place stands as ComoSeUsa draws it, in ${appearance}`, async () => {
    const renderer = await artboardRenderer();
    const space = seededSpace();
    const app = await launchAt(space, NOW, { appearance });
    const { browser } = app;
    try {
      await sizeViewport(browser, 1440, 900);
      await openWork(browser);
      await page(browser, 'click', 'Raíces', 'navigator');
      await sleep(200);
      await page(browser, 'click', 'Semilla', 'navigator');
      await eventually(() => inView(browser, 'read'), (view) => view.view === 'vv-doc-zeed-view' && view.cards.length > 0, { message: 'the Semilla in its Vista' });
      let keys;
      for (const text of ['.ds-log', '.ds-q', '.ds-card', '.ds-pj', 'vv-doc-notes .note']) {
        const before = await standing(browser, `${text} ${text === '.ds-card' ? 'p' : ''}`);
        await openInPlace(browser, text);
        const now = await standing(browser, `${text} .vv-prose`);
        // A card writes its name with its words, so they start where the name did; a person's take the room of the initials too.
        if (text !== '.ds-pj') assert.ok(Math.abs(now.left - before.left) <= 1, `the words of ${text} start at ${now.left}, and stood at ${before.left}`);
        // A line is only its words: they do not move at all.
        if (['.ds-log', 'vv-doc-notes .note'].includes(text)) assert.deepEqual(now, before, `the words of ${text} moved, or changed their type, when they opened`);
        keys ??= await keysLook(browser);
        assert.equal(await keysLook(browser), keys, `the line of keys under ${text} is not as the others`);
        if (text === '.ds-log') {
          await matchesMeasures(browser, renderer, 'a text being written', {
            board: 'ComoSeUsa', cell: 'Escribir en su sitio', dark: appearance === 'dark', read: writing,
            app: { field: '.vv-in-place-editor .vv-prose', keys: '.vv-in-place-writing > .vv-meta' },
            drawn: { field: '[data-chosen] .gi-f > div', keys: '[data-chosen] .gi-f > .vv-meta' },
          });
        }
        await closeInPlace(browser);
        assert.deepEqual(await standing(browser, `${text} ${text === '.ds-card' ? 'p' : ''}`), before, `${text} moved when it closed`);
      }
      const pencil = await browser.execute(() => {
        const held = document.activeElement.closest('.vv-in-place-pencil');
        // A window that is not the one in use, as at the login screen, draws the focus on nothing.
        return held && (document.documentElement.matches(':focus-within') ? getComputedStyle(held).opacity : 'the window is not in use');
      });
      assert.ok(['1', 'the window is not in use'].includes(pencil), `the pencil with the focus shows as ${pencil}`);
      await fitsInTheNarrowest(browser, 'vv-doc-zeed-view');
      assert.equal((await standing(browser, '.ds-log')).wide, false, 'the view is wider than the narrowest window');
    } finally {
      await app.close();
      await renderer.close();
      removeSpace(space);
    }
  });
}
