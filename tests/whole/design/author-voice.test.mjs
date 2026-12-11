// gdd:voice-2 — Compare "Tu voz" with both of its 1440 × 900 artboards.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import path from 'node:path';
import { test } from 'node:test';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { removeSpace } from '../support/space.mjs';
import { eventually } from '../support/ui.mjs';
import { DECLARED, GAP, LOG_LINES, launchVoice, makeVoiceSpace, NARRATIVE, openVoice, PASSAGES, PLACE, TRAITS } from '../support/voice.mjs';

function measures(selector, author) {
  const root = selector ? document.querySelector(selector) : document.body;
  const norm = (text) => text.replace(/\s+/g, ' ').trim();
  const inner = (text, nth = 0, within = root) => {
    const hits = [...within.querySelectorAll('*')].filter((element) => norm(element.textContent) === text);
    return hits.filter((element) => !hits.some((other) => other !== element && element.contains(other)))[nth] ?? null;
  };
  const measure = (element) => {
    if (!element) return null;
    const { x, y, width, height } = element.getBoundingClientRect();
    const style = getComputedStyle(element);
    // The drawing's Kimen controls take a font of their own in its dark twin; the app's are the app's.
    const family = element.localName.startsWith('ki-') ? '' : style.fontFamily;
    return {
      box: { x, y, width, height },
      style: [style.backgroundColor, style.color, style.fontSize, style.lineHeight, style.fontWeight, family,
        style.paddingTop, style.paddingBottom, style.paddingLeft, style.columnGap, style.borderTopWidth, style.borderTopColor,
        style.borderRadius, style.textDecorationLine].join('|'),
    };
  };
  const header = root.querySelector('header');
  const title = root.querySelector('h1');
  const sections = [...root.querySelectorAll('section')];
  const named = {
    slot: header.querySelector('.vv-controls-slot, .vv-lights'),
    author: inner(author, 0, header),
    separator: inner('/', 0, header),
    crumb: inner('Tu voz', 0, header),
    switch: header.querySelector('ki-switch'),
    title,
    intro: title.nextElementSibling,
    ...Object.fromEntries(sections.map((section, i) => [`section ${i}`, section])),
    ...Object.fromEntries(['Voz actual', 'Voz ideal', 'La distancia', 'Registro'].map((name) => [name, inner(name)])),
    'Editar 0': inner('Editar', 0),
    'Editar 1': inner('Editar', 1),
    narrative: inner('__NARRATIVE__'),
    'ideal hint': inner('Lo que declaras y lo que marcas como «esto es»'),
    'distance hint': inner('Dónde la actual aún no llega a la ideal'),
    ...Object.fromEntries(__TRAITS__.map((text, i) => [`trait ${i}`, inner(text)])),
    declared: inner('__DECLARED__'),
    ...Object.fromEntries(__PASSAGES__.map((text, i) => [`quote ${i}`, inner(text)])),
    'marked 0': inner('Esto es · __PLACE__', 0),
    'marked 1': inner('Esto es · __PLACE__', 1),
    'gap title': inner('__GAP_TITLE__'),
    'gap example': inner('«__GAP_BEFORE____GAP_CUT__»'),
    'gap cut': inner('__GAP_CUT__'),
    'gap meta': inner('0 veces en el capítulo 5', 0, sections[2]),
    ...Object.fromEntries(__LOG__.flatMap(([date, text], i) => [[`date ${i}`, inner(date)], [`log ${i}`, inner(text)]])),
  };
  const gap = named['gap title'].parentElement;
  const elements = Object.entries({ ...named, 'gap card': gap }).map(([name, element]) => [name, measure(element)]);
  return {
    words: norm(root.innerText),
    icons: [...root.querySelectorAll('ki-icon')].map((icon) => icon.getAttribute('name')),
    elements,
  };
}

const days = ['2 dic', '21 nov', '14 nov'];
const source = `(${measures.toString()})`
  .replace(/__NARRATIVE__/g, NARRATIVE)
  .replace(/__DECLARED__/g, DECLARED)
  .replace(/__PLACE__/g, PLACE)
  .replace(/__GAP_TITLE__/g, GAP.title)
  .replace(/__GAP_BEFORE__/g, GAP.before)
  .replace(/__GAP_CUT__/g, GAP.cut)
  .replace(/__TRAITS__/g, JSON.stringify(TRAITS))
  .replace(/__PASSAGES__/g, JSON.stringify(PASSAGES))
  .replace(/__LOG__/g, JSON.stringify([...LOG_LINES].reverse().map(([, text], i) => [days[i], text])));

function pruneDrawing(author) {
  document.querySelector('ki-alert').remove();
  const crumb = [...document.querySelectorAll('header span')].find((item) => item.textContent === 'Lía Montero');
  crumb.textContent = author;
  const meta = [...document.querySelectorAll('span')].find((item) => item.textContent.startsWith('4 veces'));
  // Owner decision of 2026-12-11 (A10, voicefreq-1): the gap says how often its cut is in the latest chapter. The fixture's
  // only published chapter is 5, which does not hold the phrase, so there is no earlier chapter to compare with.
  meta.textContent = '0 veces en el capítulo 5';
}

for (const [appearance, drawing] of [['light', 'Voz'], ['dark', 'OscuroVoz']]) {
  test(`voice-2 · the ${appearance} voice screen matches the canvas`, async () => {
    const space = makeVoiceSpace();
    const author = path.basename(space);
    const renderer = await artboardRenderer();
    let expected;
    let app;
    try {
      const { page } = await renderer.render(drawing);
      await page.evaluate(pruneDrawing, author);
      const font = await readFile(new URL('../../../ui/dist/vivarium/browser/fonts/literata-latin-opsz-normal.woff2', import.meta.url));
      await page.evaluate(async (data) => {
        const face = new FontFace('Literata', `url(data:font/woff2;base64,${data})`, { weight: '200 900' });
        document.fonts.add(await face.load());
      }, font.toString('base64'));
      expected = await page.evaluate(`${source}(null, ${JSON.stringify(author)})`);
    } finally {
      await renderer.close();
    }
    try {
      app = await launchVoice(space, { appearance });
      const { browser } = app;
      await sizeViewport(browser, 1440, 900);
      await openVoice(browser);
      await eventually(() => browser.execute(() => document.fonts.check('500 30px Literata')), Boolean, { message: 'Literata reaching the voice screen' });
      const shown = await browser.execute(`return ${source}('vv-voice', ${JSON.stringify(author)});`);
      assert.ok(shown && expected);
      assert.equal(shown.words, expected.words);
      assert.deepEqual(shown.icons, expected.icons);
      const differences = new Differences(drawing);
      differences.equal('the elements it measures', shown.elements.map(([name]) => name).join(', '), expected.elements.map(([name]) => name).join(', '));
      shown.elements.forEach(([name, item], i) => {
        const wanted = expected.elements[i][1];
        differences.ok(`${name} is on screen`, item && wanted);
        if (!item || !wanted) return;
        for (const edge of Object.keys(item.box)) differences.near(`${name} ${edge}`, item.box[edge], wanted.box[edge], 1);
        // The window controls are drawn as three dots and shown by the window itself: only their box is compared.
        if (name !== 'slot') differences.equal(`${name} computed style`, item.style, wanted.style);
      });
      differences.assertNone();
    } finally {
      await app?.close();
      removeSpace(space);
    }
  });
}
