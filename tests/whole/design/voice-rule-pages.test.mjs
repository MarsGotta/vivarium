// gdd:docs-voice-pages-framed — «Preferencias» and «Topes y dialecto», the two pages reached from the foot of Tu voz, match the
// design canvas in the centre of the workspace: Preferencias.dc.html and Topes.dc.html (and their Oscuro twins), at 1440×900.
// Each artboard is rendered in WebKit and measured with the same page-side function as the app: where the title, the lines under
// it, the section heading, the first card or field and its button sit, how they are set and what colors they take. The width of a
// word is not compared, because the drawing is rendered without the fonts the app ships.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { setTimeout as sleep } from 'node:timers/promises';
import { artboardRenderer } from '../support/artboard.mjs';
import { Differences, sizeViewport } from '../support/design-page.mjs';
import { languageApp, languageSpace } from '../support/language.mjs';
import { chooseFromSpaceMenu, eventually, openWork, page } from '../support/ui.mjs';

const VOICE_INDEX = ['voice/index.md', '---\nokf_version: "0.3"\ntitle: Voz\ntype: Voice\n---\n'];
const RULES = [
  'voice/preferences.md',
  '---\ntype: Preferences\n---\n\n# Preferencias\n\n## Nada de reproches fuera de lugar\n- Id: p1\n- Escena: intimidad\n- Antes: «Siempre llegas tarde»\n- Después: «Se quedó mirando la puerta»\n- Desde: 2026-12-09\n- Veces: 2\n- Origen: Cierre de la parte 2\n\n## Las pausas las cuenta el gesto, no el narrador\n- Id: p2\n- Escena: intimidad\n- Desde: 2026-12-02\n- Veces: 1\n- Origen: Cierre de la parte 1\n',
];
const CAPS = ['voice/caps.md', '---\ntype: Caps\n---\n\n# Topes\n\n## Todas mis obras\n- Frase media: 18\n- Prohibido: de repente, como si\n- Límite: despacio = 5\n'];
const PART = 'El muelle olía a gasóleo frío.\n';

/** The one page-side function: where the pieces of the page sit in the main region and how they are set. */
const MEASURE = `(function (spec) {
  const round = (n) => Math.round(n * 10) / 10;
  const shown = (el) => el.getClientRects().length > 0 && getComputedStyle(el).visibility !== 'hidden';
  const all = [...document.querySelectorAll('main')].filter(shown).flatMap((m) => [m, ...m.querySelectorAll('*')]);
  const main = all.find((e) => e.localName === 'main' && e.querySelector('h1') && shown(e));
  const at = main.getBoundingClientRect();
  const inside = (root) => [root, ...root.querySelectorAll('*')].filter(shown);
  const nodes = inside(main);
  // A Kimen element takes its face from its own token, which the Oscuro wrapper of an artboard does not set the way the app does: only the face of the page's own text is compared.
  const type = (el) => { const s = getComputedStyle(el); return [s.fontSize, s.fontWeight, s.color, String(Math.round(parseFloat(s.lineHeight) * 10) / 10), el.localName.startsWith('ki-') ? '' : s.fontFamily.split(',')[0].replace(/["']/g, '')].join('|'); };
  const piece = (el, look) => { if (!el) return null; const r = el.getBoundingClientRect(); const s = getComputedStyle(el); return { top: round(r.top - at.top), left: round(r.left - at.left), width: round(r.width), height: round(r.height), type: type(el), look: look ? [s.backgroundColor, s.borderTopColor, s.borderTopWidth, s.borderTopLeftRadius].join('|') : '' }; };
  const h1 = nodes.find((e) => e.localName === 'h1');
  const button = nodes.find((e) => e.localName === 'ki-button' && e.textContent.trim() === spec.button);
  return {
    title: piece(h1),
    intro: piece(h1.nextElementSibling),
    group: piece(nodes.find((e) => e.localName === 'h2')),
    first: piece(nodes.find(spec.first), true),
    button: piece(button),
    mainWidth: round(at.width),
  };
})`;

const SPECS = {
  preferences: { row: 'Preferencias', button: 'Añadir una regla', first: (e) => e.classList.contains('rule') || e.classList.contains('vv-rule'), extra: [RULES] },
  caps: { row: 'Topes y dialecto', button: 'Añadir un tope', first: (e) => e.localName === 'ki-select', extra: [CAPS] },
};
const specSource = (spec) => `{ button: ${JSON.stringify(spec.button)}, first: ${spec.first.toString()} }`;

function compare(app, drawn, what) {
  const d = new Differences(what);
  for (const name of ['title', 'intro', 'group', 'first', 'button']) {
    const a = app[name];
    const b = drawn[name];
    if (!a || !b) {
      d.ok(`${name} is shown in the app and in the drawing`, false, `app ${Boolean(a)}, drawing ${Boolean(b)}`);
      continue;
    }
    d.near(`${name}: top (drawn ${b.top})`, a.top, b.top, 2);
    d.near(`${name}: left (drawn ${b.left})`, a.left, b.left, 2);
    if (name === 'first') d.near(`${name}: width (drawn ${b.width})`, a.width, b.width, 2);
    if (name !== 'first') d.equal(`${name}: size, weight, color, leading and face`, a.type, b.type);
    else d.equal(`${name}: background, border and radius`, a.look, b.look);
  }
  d.assertNone();
}

for (const [appearance, prefix] of [['light', ''], ['dark', 'Oscuro']]) {
  for (const [name, board] of [['preferences', 'Preferencias'], ['caps', 'Topes']]) {
    const spec = SPECS[name];
    test(`docs-voice-pages-framed · in the ${appearance} appearance «${spec.row}» in the centre of the workspace matches ${prefix}${board}.dc.html in place, type and colors`, async (t) => {
      const renderer = await artboardRenderer();
      t.after(() => renderer.close());
      const { page: drawing } = await renderer.render(`${prefix}${board}`);
      await sleep(300);
      const drawn = await drawing.evaluate(`(${MEASURE})(${specSource(spec)})`);
      const space = languageSpace(t, PART, { extra: [VOICE_INDEX, ...spec.extra] });
      const { browser } = await languageApp(t, space, { appearance });
      await sizeViewport(browser, 1440, 900);
      await openWork(browser, 'Tidewater');
      await chooseFromSpaceMenu(browser, 'Tu voz');
      await eventually(() => page(browser, 'shownWords', null), (words) => words.includes('Voz actual'), { message: 'Tu voz' });
      await page(browser, 'click', spec.row, null);
      await eventually(() => browser.execute(() => Boolean(document.querySelector('vv-preferences h1, vv-caps h1'))), Boolean, { message: spec.row });
      await eventually(() => browser.execute('return document.fonts.status'), (status) => status === 'loaded', { message: 'the fonts' });
      await sleep(500);
      const measured = await browser.execute(`return (${MEASURE})(${specSource(spec)})`);
      compare(measured, drawn, `${spec.row} in the ${appearance} appearance does not match ${prefix}${board}.dc.html`);
      assert.equal(measured.mainWidth > 1000, true, 'the page stands in the centre of the workspace, beside the lateral');
    });
  }
}
