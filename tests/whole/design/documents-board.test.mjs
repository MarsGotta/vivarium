// gdd:design-docs-1 — A document of the work (Semilla) and the practice guide, written in the editor, look as SemillaTexto.dc.html draws
// the text of a document, at 1440×900, light and dark. SemillaTexto took the place of «Documento» and «GuiaPractica» on the canvas of
// 24 December; it has no dark twin, so the board itself is drawn under the dark theme. Each is rendered in WebKit and measured with the
// same page-side function as the app: where the eyebrow, the title, the line under it and the text start, their type and their colors.
// The width of a word is not compared, because the drawing is rendered without the fonts the app ships.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { launchApp } from '../support/app.mjs';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { removeSpace } from '../support/space.mjs';
import { chooseFromSpaceMenu, eventually, openWork, page } from '../support/ui.mjs';
import { showText } from '../support/document-views.mjs';
import { launchAt } from '../support/resume.mjs';
import { spaceWith } from '../support/work-documents.mjs';

const ZEED = {
  eyebrow: (text) => text === 'La obra · Semilla',
  line: (text) => /^Actualizada el .* · la lee la IA antes de proponer nada$/.test(text),
};
const GUIDE = {
  eyebrow: (text) => text.endsWith(' · Guía de práctica'),
  line: (text) => text.startsWith('Aquí anotas qué estás practicando'),
};

/** One page-side function: where the pieces sit in the centre of the window and how they are set. */
const MEASURE = `(function (spec) {
  const round = (n) => Math.round(n * 10) / 10;
  const shown = (el) => el.getClientRects().length > 0 && getComputedStyle(el).visibility !== 'hidden';
  const walk = (root) => { const out = []; const stack = [root]; while (stack.length) { const n = stack.pop(); if (n.nodeType === 1) out.push(n); if (n.children) stack.push(...[...n.children].reverse()); } return out; };
  const own = (el) => [...el.childNodes].filter((n) => n.nodeType === 3).map((n) => n.data).join(' ').replace(/\\s+/g, ' ').trim();
  const main = walk(document.body).find((e) => e.localName === 'main' && shown(e));
  const at = main.getBoundingClientRect();
  const type = (el) => { const s = getComputedStyle(el); return [s.fontSize, s.fontWeight, s.color, String(Math.round(parseFloat(s.lineHeight) * 10) / 10), s.fontFamily.split(',')[0].replace(/["']/g, '')].join('|'); };
  const piece = (el) => { if (!el) return null; const r = el.getBoundingClientRect(); return { top: round(r.top - at.top), left: round(r.left - at.left), height: round(r.height), type: type(el) }; };
  const all = walk(main).filter(shown);
  const prose = all.find((e) => e.classList.contains('ProseMirror') || e.classList.contains('vv-prose'));
  return {
    eyebrow: piece(all.find((e) => spec.eyebrow(own(e)))),
    line: piece(all.find((e) => spec.line(own(e)))),
    title: piece(all.find((e) => e.localName === 'h1' && !prose?.contains(e))),
    heading: piece(prose && walk(prose).find((e) => e.localName === 'h2')),
    first: piece(prose && walk(prose).find((e) => e.localName === 'h1')),
    prose: piece(prose),
    noPanel: !walk(document.body).some((e) => e.localName === 'aside' && shown(e)),
    mainWidth: round(at.width),
  };
})`;

const specSource = (spec) => `{ eyebrow: ${spec.eyebrow.toString()}, line: ${spec.line.toString()} }`;
const measure = (spec) => `return ${MEASURE}(${specSource(spec)})`;

function compare(app, drawn, what, { guide }) {
  const d = new Differences(what);
  // The guide has no line under its eyebrow (R65 of the design review): the page is the author's text alone, and its own first
  // heading stands where the board draws the title of the document.
  for (const [name, as] of guide ? [['eyebrow', 'eyebrow'], ['first', 'title'], ['heading', 'heading']] : [['eyebrow', 'eyebrow'], ['title', 'title'], ['line', 'line'], ['prose', 'prose']]) {
    const a = app[name];
    const b = drawn[as];
    if (!a || !b) {
      d.ok(`${name} is shown in the app and in the drawing`, false, `app ${Boolean(a)}, drawing ${Boolean(b)}`);
      continue;
    }
    // Under the guide's heading stands its own text, which the board's document does not have: only where it starts from the left.
    if (!(guide && name === 'heading')) d.near(`${name}: top (drawn ${b.top})`, a.top, b.top, 2);
    d.near(`${name}: left (drawn ${b.left})`, a.left, b.left, 2);
    if (name !== 'prose') d.equal(`${name}: size, weight, color, leading and face`, a.type, b.type);
  }
  d.ok('the drawing has no panel and neither has the app', app.noPanel === drawn.noPanel);
  d.assertNone();
}

const CASES = [
  { name: 'Semilla', spec: ZEED, guide: false },
  { name: 'the practice guide', spec: GUIDE, guide: true },
];
const darken = () => {
  document.body.classList.add('vv-dark');
  document.body.setAttribute('data-ki-theme', 'vivarium');
  document.body.setAttribute('data-ki-color-scheme', 'dark');
};

for (const appearance of ['light', 'dark']) {
  for (const { name, spec, guide } of CASES) {
    test(`design-docs-1 · in the ${appearance} appearance ${name} matches SemillaTexto.dc.html in place, type and colors`, async () => {
      const renderer = await artboardRenderer();
      const space = spaceWith(['zeed.md', 'tone.md']);
      let app;
      try {
        const { page: drawing } = await renderer.render('SemillaTexto');
        if (appearance === 'dark') await drawing.evaluate(`(${darken.toString()})()`);
        await sleep(300);
        const drawn = await drawing.evaluate(`(${MEASURE})(${specSource(ZEED)})`);
        app = await launchAt(space, new Date(2026, 11, 13, 10, 0, 0), { appearance });
        const { browser } = app;
        await sizeViewport(browser, 1440, 900);
        await openWork(browser);
        if (guide) {
          await chooseFromSpaceMenu(browser, 'Guía de práctica');
          await page(browser, 'click', 'Crear la guía', null);
          // P19: the guide opens in its Vista; this board draws its text, which «Texto» shows.
          await showText(browser);
          await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-practice .ProseMirror h2'))), Boolean, { message: 'the guide in the editor' });
        } else {
          await page(browser, 'click', 'Raíces', 'navigator');
          await sleep(200);
          await page(browser, 'click', 'Semilla', 'navigator');
          // P19: the Semilla opens in its Vista; this board draws its text, which «Texto» shows.
          await showText(browser);
          await eventually(() => page(browser, 'editor'), (editor) => editor.exists && editor.title === 'Semilla', { message: 'Semilla open' });
        }
        await eventually(() => browser.execute('return document.fonts.status'), (status) => status === 'loaded', { message: 'the fonts' });
        await sleep(500);
        const measured = await browser.execute(measure(spec));
        compare(measured, drawn, `${name} in the ${appearance} appearance does not match SemillaTexto.dc.html`, { guide });
        assert.equal(measured.mainWidth > 1000, true);
      } finally {
        await app?.close();
        await renderer.close();
        removeSpace(space);
      }
    });
  }
}
